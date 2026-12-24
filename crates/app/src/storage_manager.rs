//! Unified multi-tiered storage engine, persistence manager, PWA install bridge, and diagnostics.
//!
//! Core storage routing, diagnostics, versioned migration, and download triggers are delegated
//! to `spodeian_persist`, while retaining backwards-compatible RON fallback for legacy
//! desktop and `eframe::Storage` entries.

pub use spodeian_persist::app_store::SaveOutcome;
pub use spodeian_persist::{
    KeyValueStorage, MEMORY_WORKING_SET_LIMIT, OpenOptions, StorageBackend, StorageDiagnostics,
    StorageError, StoreState, query_storage_diagnostics, request_persistent_storage,
    trigger_binary_download, trigger_pwa_install, trigger_text_download,
};

use serde::{Deserialize, Serialize};
use spodeian_persist::StoreHandle;
use tracing::{info, warn};

/// Dedicated storage key used across `eframe::Storage`, `localStorage`, and native CAS routing.
pub const DEDICATED_STORAGE_KEY: &str = "serverless_template_app_state";

/// Read-only adapter exposing an `&dyn eframe::Storage` as [`spodeian_persist::KeyValueStorage`].
pub struct EframeStorageAdapter<'a>(pub &'a dyn eframe::Storage);

impl KeyValueStorage for EframeStorageAdapter<'_> {
    fn get_string(&self, key: &str) -> Option<String> {
        self.0.get_string(key)
    }

    fn set_string(&mut self, _key: &str, _value: String) {}
}

const fn finalize_loaded_state(mut state: shared::AppState) -> shared::AppState {
    if state.schema_version == 0 {
        state.schema_version = shared::CURRENT_SCHEMA_VERSION;
    }
    state
}

/// Dual-format deserializer for [`shared::AppState`], delegating versioned/raw JSON parsing to
/// `spodeian_persist::StateMigrator` and falling back to legacy RON payloads.
pub fn deserialize_app_state(content: &str) -> Result<shared::AppState, StorageError> {
    spodeian_persist::StateMigrator::deserialize_with_fallback(content, |trimmed| {
        ron::from_str::<shared::AppState>(trimmed)
            .map_err(|e| StorageError::DeserializationFailed(e.to_string()))
    })
    .map(finalize_loaded_state)
}

/// Multi-tiered loader for [`shared::AppState`].
/// Checks `eframe::Storage` (dedicated and legacy keys, JSON or RON) and browser `localStorage`
/// on `wasm32` via `spodeian_persist::load_state_multi_tier_keys` with RON fallback.
pub fn load_state_multi_tier(storage: Option<&dyn eframe::Storage>) -> Option<shared::AppState> {
    let adapter = storage.map(EframeStorageAdapter);
    if let Some(state) = spodeian_persist::load_state_multi_tier_keys::<shared::AppState>(
        adapter.as_ref().map(|a| a as &dyn KeyValueStorage),
        &[DEDICATED_STORAGE_KEY, eframe::APP_KEY],
        None,
    ) {
        return Some(finalize_loaded_state(state));
    }

    #[cfg(target_arch = "wasm32")]
    if let Some(window) = web_sys::window()
        && let Ok(Some(local_storage)) = window.local_storage()
    {
        for &key in &[DEDICATED_STORAGE_KEY, eframe::APP_KEY] {
            if let Ok(Some(content)) = local_storage.get_item(key) {
                match deserialize_app_state(&content) {
                    Ok(state) => {
                        info!("Restored legacy RON state from localStorage [{key}]");
                        return Some(state);
                    }
                    Err(e) => {
                        warn!("Failed to parse state from localStorage [{key}]: {e}");
                    }
                }
            }
        }
    }

    if let Some(storage) = storage {
        for &key in &[DEDICATED_STORAGE_KEY, eframe::APP_KEY] {
            if let Some(raw) = storage.get_string(key) {
                match deserialize_app_state(&raw) {
                    Ok(state) => {
                        info!("Restored legacy state from eframe::Storage [{key}]");
                        return Some(state);
                    }
                    Err(e) => {
                        warn!("Failed to parse state from eframe::Storage [{key}]: {e}");
                    }
                }
            }
        }

        if let Some(state) = eframe::get_value::<shared::AppState>(storage, eframe::APP_KEY) {
            info!("Restored AppState from eframe::get_value (RON).");
            return Some(finalize_loaded_state(state));
        }
    }

    None
}

/// [`shared::AppState`] as [`DurableStore`] writes it: the same JSON, inside a versioned envelope.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SavedState(pub shared::AppState);

impl StoreState for SavedState {
    const SCHEMA: u32 = shared::CURRENT_SCHEMA_VERSION;

    fn migrate(_from_schema: u32, raw: serde_json::Value) -> Result<Self, StorageError> {
        serde_json::from_value(raw)
            .map(|state| Self(finalize_loaded_state(state)))
            .map_err(|e| StorageError::DeserializationFailed(e.to_string()))
    }
}

/// Where the state lives, and where earlier versions left it: one IndexedDB record written
/// by `WebStateStore`, and before that `localStorage`.
#[must_use]
pub fn store_options() -> OpenOptions {
    OpenOptions::new(shared::SITE.id)
        .with_legacy_database("spodeian-egui-template", DEDICATED_STORAGE_KEY)
        .with_legacy_keys([DEDICATED_STORAGE_KEY, eframe::APP_KEY])
}

/// The app's [`StoreHandle`]: loaded once, saved in the background when the state changes.
/// Used in the browser; native builds persist through `eframe::App::save`.
#[derive(Debug)]
pub struct DurableStore {
    handle: StoreHandle<SavedState>,
    /// What was last loaded or queued, so an unchanged state is not rewritten.
    last_saved: Option<shared::AppState>,
}

impl DurableStore {
    /// Opens the store. `on_change` runs when a load or save result is ready.
    pub fn open(options: OpenOptions, on_change: impl Fn() + 'static) -> Self {
        Self {
            handle: StoreHandle::open(options, on_change),
            last_saved: None,
        }
    }

    /// The result of opening, once: `Ok(None)` means nothing was saved yet. After an
    /// `Err`, saves fail so that data which could not be read is never overwritten.
    pub fn take_loaded(&mut self) -> Option<Result<Option<shared::AppState>, StorageError>> {
        let loaded = self.handle.take_loaded()?.map(|saved| saved.map(|s| s.0));
        if let Ok(state) = &loaded {
            #[cfg(target_arch = "wasm32")]
            delete_write_only_mirror();
            if state.is_some() {
                self.last_saved.clone_from(state);
            }
        }
        Some(loaded)
    }

    /// The result of the most recent finished save, once.
    pub fn take_outcome(&mut self) -> Option<SaveOutcome> {
        let outcome = self.handle.take_outcome()?;
        if !outcome.is_saved() {
            // Try again at the next save, even if nothing has changed by then.
            self.last_saved = None;
        }
        Some(outcome)
    }

    /// Queues `state` to be written, unless it is what was last loaded or queued.
    pub fn queue_save(&mut self, state: &shared::AppState) {
        if self.last_saved.as_ref() == Some(state) {
            return;
        }
        self.last_saved = Some(state.clone());
        self.handle.queue_save(SavedState(state.clone()));
    }
}

/// Versions that kept the state in `localStorage` also mirrored it into this database, which
/// nothing read.
#[cfg(target_arch = "wasm32")]
fn delete_write_only_mirror() {
    if let Some(Ok(Some(factory))) = web_sys::window().map(|w| w.indexed_db())
        && factory
            .delete_database("app_template_offline_store")
            .is_err()
    {
        warn!("Could not delete the old storage mirror");
    }
}
