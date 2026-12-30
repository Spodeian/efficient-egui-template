//! Web entrypoint and WebRunner for the standalone egui template.
#![deny(missing_docs)]

#[cfg(target_arch = "wasm32")]
use app::TemplateApp;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, prelude::*};

/// Mounts [`app::TemplateApp`] onto `#egui_canvas` in the browser.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
    let _ = eframe::WebLogger::init(log::LevelFilter::Debug);

    wasm_bindgen_futures::spawn_local(async move {
        let Some(document) = web_sys::window().and_then(|win| win.document()) else {
            log::error!("Failed to obtain web window or document");
            return;
        };
        let loading = document.get_element_by_id("egui_loading");
        let error_el = document.get_element_by_id("egui_error");

        let show_error = |msg: &str| {
            log::error!("{msg}");
            if let Some(el) = &loading {
                let _ = el.set_attribute("hidden", "");
            }
            if let Some(el) = &error_el {
                let _ = el.remove_attribute("hidden");
                el.set_text_content(Some(msg));
            }
        };

        let Some(canvas) = document
            .get_element_by_id("egui_canvas")
            .and_then(|el| el.dyn_into::<web_sys::HtmlCanvasElement>().ok())
        else {
            show_error("Canvas element 'egui_canvas' was not found.");
            return;
        };

        let web_options = eframe::WebOptions::default();
        let runner = eframe::WebRunner::new();
        match runner
            .start(
                canvas,
                web_options,
                Box::new(|cc| Ok(Box::new(TemplateApp::new(cc)))),
            )
            .await
        {
            Ok(()) => {
                if let Some(el) = &loading {
                    let _ = el.set_attribute("hidden", "");
                }
            }
            Err(err) => {
                show_error(&format!("Unable to start the application: {err:?}"));
            }
        }
    });
}
