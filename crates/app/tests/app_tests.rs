use app::{TemplateApp, ThemeMode};
use eframe::egui;

fn frame(app: &mut TemplateApp) {
    let ctx = egui::Context::default();
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| app.show(ui));
    output.textures_delta.clear();
}

#[test]
fn adding_and_removing_items_renders_cleanly() {
    let mut app = TemplateApp::default();
    assert_eq!(app.theme, ThemeMode::Dark);
    app.state.add("kept").unwrap();
    frame(&mut app);
    assert_eq!(app.error(), None);
    assert_eq!(app.state.items.len(), 1);
    let id = app.state.items[0].id;
    app.state.remove(id);
    assert!(app.state.items.is_empty());
}
