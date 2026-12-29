//! Standalone egui starter app: a saved list with dark/light theming, About dialog, and
//! browser accessibility (`egui-web-accesskit` + `egui-focus-recovery` from crates.io).
#![deny(missing_docs)]

use eframe::egui;
use serde::{Deserialize, Serialize};
use shared::{AppState, SITE};

/// Storage key used with `eframe::Storage` (file on native, `localStorage` in browsers).
const STATE_KEY: &str = "app_state";
const THEME_KEY: &str = "theme_mode";

/// Light or dark theme preference.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeMode {
    /// Dark palette.
    #[default]
    Dark,
    /// Light palette.
    Light,
}

/// The app's state and view.
#[derive(Debug, Default)]
pub struct TemplateApp {
    /// Saved list items.
    pub state: AppState,
    /// Active theme mode.
    pub theme: ThemeMode,
    /// Whether the About window is open.
    pub about_open: bool,
    /// Title currently being typed.
    pub draft: String,
    /// Last persistence error, if any.
    error: Option<String>,
}

impl TemplateApp {
    /// Restores saved state and wires browser accessibility helpers when built for `wasm32`.
    #[must_use]
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        #[cfg(all(target_arch = "wasm32", feature = "accesskit"))]
        {
            // Mirrors egui's AccessKit tree into the DOM and preserves focus across dynamic updates.
            cc.egui_ctx
                .add_plugin(egui_web_accesskit::WebAccessKitPlugin::new("egui_canvas"));
            cc.egui_ctx
                .add_plugin(egui_focus_recovery::FocusRecoveryPlugin::default());
        }

        let mut app = Self::default();
        if let Some(storage) = cc.storage {
            if let Some(raw) = storage.get_string(STATE_KEY) {
                match serde_json::from_str::<AppState>(&raw) {
                    Ok(state) => app.state = state,
                    Err(e) => app.error = Some(format!("Saved data could not be read: {e}")),
                }
            }
            if let Some(raw) = storage.get_string(THEME_KEY)
                && let Ok(theme) = serde_json::from_str::<ThemeMode>(&raw)
            {
                app.theme = theme;
            }
        }
        app.apply_theme(&cc.egui_ctx);
        app
    }

    /// Last persistence error, if any.
    #[must_use]
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    fn apply_theme(&self, ctx: &egui::Context) {
        let visuals = match self.theme {
            ThemeMode::Dark => egui::Visuals::dark(),
            ThemeMode::Light => egui::Visuals::light(),
        };
        ctx.set_visuals(visuals);
    }

    /// Draws one frame.
    pub fn show(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top("top_bar").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.strong(SITE.name);
                ui.separator();
                let next_label = match self.theme {
                    ThemeMode::Dark => "Light theme",
                    ThemeMode::Light => "Dark theme",
                };
                if ui.button(next_label).clicked() {
                    self.theme = match self.theme {
                        ThemeMode::Dark => ThemeMode::Light,
                        ThemeMode::Light => ThemeMode::Dark,
                    };
                    self.apply_theme(ui.ctx());
                }
                if ui.button("About").clicked() {
                    self.about_open = !self.about_open;
                }
            });
        });

        if self.about_open {
            egui::Window::new("About")
                .open(&mut self.about_open)
                .collapsible(false)
                .resizable(false)
                .show(ui.ctx(), |ui| {
                    ui.label(SITE.description);
                    ui.small("Built with Rust, egui, and eframe.");
                });
        }

        egui::CentralPanel::default().show(ui, |ui| {
            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            self.list(ui);
        });
    }

    fn list(&mut self, ui: &mut egui::Ui) {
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
            }
        });
        ui.separator();
        if self.state.items.is_empty() {
            ui.label("Nothing here yet.");
        }
        let mut removed = None;
        egui::ScrollArea::vertical().show(ui, |ui| {
            for item in &mut self.state.items {
                ui.push_id(item.id, |ui| {
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut item.done, &item.title);
                        if ui.button("Delete").clicked() {
                            removed = Some(item.id);
                        }
                    });
                });
            }
        });
        if let Some(id) = removed {
            self.state.remove(id);
        }
    }
}

impl eframe::App for TemplateApp {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if self.error.is_none()
            && let Ok(raw) = serde_json::to_string(&self.state)
        {
            storage.set_string(STATE_KEY, raw);
        }
        if let Ok(raw) = serde_json::to_string(&self.theme) {
            storage.set_string(THEME_KEY, raw);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}

// {%- if include_mobile %}
#[cfg(any(target_os = "android", target_os = "ios"))]
fn run_mobile(mut options: eframe::NativeOptions, data_dir: Option<std::path::PathBuf>) {
    if let Some(dir) = data_dir {
        options.persistence_path = Some(dir.join("app.ron"));
    }
    if let Err(e) = eframe::run_native(
        "{{project-name}}",
        options,
        Box::new(|cc| Ok(Box::new(TemplateApp::new(cc)))),
    ) {
        tracing::error!("Failed to run the egui app: {e}");
    }
}

#[cfg(target_os = "android")]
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
    let data_dir =
        std::env::home_dir().map(|home| home.join("Library").join("Application Support"));
    run_mobile(eframe::NativeOptions::default(), data_dir);
}
// {%- endif %}
