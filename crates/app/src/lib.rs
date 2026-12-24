//! The egui app: a small saved list on the site kit's shell. Replace [`TemplateApp::show`]'s
//! central panel, and `shared::AppState`, with your own.
#![deny(missing_docs)]

use eframe::egui;
use shared::{AppState, SITE};
use spodeian_persist::{OpenOptions, StoreHandle};
#[cfg(not(target_arch = "wasm32"))]
use spodeian_site::prefs::Preferences;
use spodeian_ui::site::{SiteUiState, about_window, apply_prefs, site_top_bar};

/// Where the desktop and mobile apps keep the display choices; the browser uses the site
/// kit's key, which the static pages read too.
#[cfg(not(target_arch = "wasm32"))]
const PREFS_KEY: &str = "prefs";

/// Where the state is saved. Mobile hosts add their data folder with `with_dir`.
#[must_use]
pub fn store_options() -> OpenOptions {
    OpenOptions::new(SITE.id)
}

/// The app's state and view.
#[derive(Debug, Default)]
pub struct TemplateApp {
    /// What is saved.
    pub state: AppState,
    /// The visitor's display choices and the About window.
    pub shell: SiteUiState,
    /// The title being typed.
    pub draft: String,
    /// `None` keeps the state in memory only, as tests do.
    store: Option<StoreHandle<AppState>>,
    /// Set once the saved state has been read, so that it is not edited before then.
    loading: bool,
    /// Why the last load or save failed.
    error: Option<String>,
}

impl TemplateApp {
    /// Restores the display choices and opens the store.
    #[must_use]
    pub fn new(cc: &eframe::CreationContext<'_>, options: OpenOptions) -> Self {
        // Screen readers can't see inside a canvas: mirror egui's tree into the page, and
        // recover keyboard focus when a widget disappears.
        #[cfg(feature = "accesskit")]
        spodeian_ui::web::install_accesskit(&cc.egui_ctx, "egui_canvas");

        #[cfg(target_arch = "wasm32")]
        let prefs = spodeian_site::web::load_web(SITE.id);
        #[cfg(not(target_arch = "wasm32"))]
        let prefs = cc
            .storage
            .and_then(|storage| storage.get_string(PREFS_KEY))
            .map(|text| Preferences::decode(&text))
            .unwrap_or_default();
        // egui remembers its own zoom between runs, and `apply_prefs` only sets it on a
        // change, so start from the stored choice.
        cc.egui_ctx.set_zoom_factor(prefs.font_scale.value());

        let mut app = Self::open(&cc.egui_ctx, options);
        app.shell.prefs = prefs;
        app
    }

    /// The app over the store named by `options`, without a window. The browser reads the
    /// store after this returns.
    #[must_use]
    pub fn open(ctx: &egui::Context, options: OpenOptions) -> Self {
        let ctx = ctx.clone();
        let store = StoreHandle::open(options, move || ctx.request_repaint());
        let mut app = Self {
            store: Some(store),
            loading: true,
            ..Self::default()
        };
        app.poll_store();
        app
    }

    /// Why the last load or save failed, if it did.
    #[must_use]
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    /// Saves the state. Call after a change, not every frame: native saves write at once.
    pub fn save_state(&mut self) {
        if let Some(store) = &self.store {
            store.queue_save(self.state.clone());
        }
    }

    fn poll_store(&mut self) {
        let Some(store) = &self.store else { return };
        if let Some(loaded) = store.take_loaded() {
            self.loading = false;
            match loaded {
                Ok(Some(state)) => self.state = state,
                Ok(None) => {}
                // The store refuses to write over what it could not read.
                Err(e) => self.error = Some(format!("Saved data could not be read: {e}")),
            }
        }
        match store.take_outcome() {
            Some(spodeian_persist::SaveOutcome::Failed(e)) => {
                self.error = Some(format!("Not saved: {e}"));
            }
            Some(_) => self.error = None,
            None => {}
        }
    }

    /// Draws one frame.
    pub fn show(&mut self, ui: &mut egui::Ui) {
        apply_prefs(ui.ctx(), &SITE, &self.shell.prefs);
        self.poll_store();
        egui::Panel::top("top_bar").show(ui, |ui| {
            if site_top_bar(ui, &SITE, &mut self.shell) {
                // Native choices are written by `eframe::App::save`.
                #[cfg(target_arch = "wasm32")]
                spodeian_site::web::save_web(SITE.id, &self.shell.prefs, None);
            }
        });
        about_window(ui.ctx(), &SITE, &mut self.shell.about_open);
        egui::CentralPanel::default().show(ui, |ui| {
            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            if self.loading {
                ui.spinner();
                return;
            }
            self.list(ui);
        });
    }

    fn list(&mut self, ui: &mut egui::Ui) {
        let mut changed = false;
        ui.horizontal_wrapped(|ui| {
            let label = ui.label("New item");
            let field = ui
                .text_edit_singleline(&mut self.draft)
                .labelled_by(label.id);
            let entered = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let valid = shared::check_title(&self.draft).is_ok();
            let clicked = ui
                .add_enabled(valid, egui::Button::new("Add item"))
                .clicked();
            if (entered || clicked) && self.state.add(&self.draft).is_ok() {
                self.draft.clear();
                changed = true;
            }
        });
        ui.separator();
        if self.state.items.is_empty() {
            ui.label("Nothing here yet.");
        }
        let mut removed = None;
        egui::ScrollArea::vertical().show(ui, |ui| {
            for item in &mut self.state.items {
                // Ids by item, not by position, so focus never moves to another row.
                ui.push_id(item.id, |ui| {
                    ui.horizontal(|ui| {
                        changed |= ui.checkbox(&mut item.done, &item.title).changed();
                        if ui.button("Delete").clicked() {
                            removed = Some(item.id);
                        }
                    });
                });
            }
        });
        if let Some(id) = removed {
            self.state.remove(id);
            changed = true;
        }
        if changed {
            self.save_state();
        }
    }
}

impl eframe::App for TemplateApp {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        #[cfg(not(target_arch = "wasm32"))]
        storage.set_string(PREFS_KEY, self.shell.prefs.encode());
        // The browser saves the choices when they change.
        #[cfg(target_arch = "wasm32")]
        let _ = storage;
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}

// {%- if include_mobile %}
#[cfg(any(target_os = "android", target_os = "ios"))]
fn run_mobile(mut options: eframe::NativeOptions, data_dir: Option<std::path::PathBuf>) {
    spodeian_telemetry::init_default();
    let store = match data_dir {
        Some(dir) => {
            options.persistence_path = Some(dir.join("app.ron"));
            store_options().with_dir(dir)
        }
        None => {
            tracing::warn!("No app data folder found; state may not be saved.");
            store_options()
        }
    };
    if let Err(e) = eframe::run_native(
        "{{project-name}}",
        options,
        Box::new(move |cc| Ok(Box::new(TemplateApp::new(cc, store)))),
    ) {
        tracing::error!("Failed to run the egui app: {e}");
    }
}

#[cfg(target_os = "android")]
// The Android runtime looks this symbol up by name.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    let data_dir = app.internal_data_path();
    let options = eframe::NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };
    run_mobile(options, data_dir);
}

/// iOS entry point. Call it from the host app's `main`; it does not return.
#[cfg(target_os = "ios")]
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn ios_main() {
    // HOME is the app's sandbox; Library/Application Support is private to the app and backed up.
    let data_dir =
        std::env::home_dir().map(|home| home.join("Library").join("Application Support"));
    run_mobile(eframe::NativeOptions::default(), data_dir);
}
// {%- endif %}
