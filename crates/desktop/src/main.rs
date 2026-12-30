//! Native desktop application runner for the standalone egui template.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use app::TemplateApp;
use eframe::NativeOptions;
use eframe::egui;

#[cfg(all(not(target_arch = "wasm32"), feature = "mimalloc"))]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> eframe::Result<()> {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .try_init();

    let options = NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(shared::SITE.name)
            .with_inner_size([1100.0, 750.0])
            .with_min_inner_size([320.0, 240.0]),
        ..Default::default()
    };

    eframe::run_native(
        "{{project-name}}",
        options,
        Box::new(|cc| Ok(Box::new(TemplateApp::new(cc)))),
    )
}
