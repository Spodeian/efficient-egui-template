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
    assert_eq!(app.theme, ThemeMode::System);
    assert_eq!(app.theme.next(), ThemeMode::Dark);
    assert_eq!(app.theme.next().next(), ThemeMode::Light);
    assert_eq!(app.theme.next().next().next(), ThemeMode::System);
    app.state.add("kept").unwrap();
    frame(&mut app);
    assert_eq!(app.error(), None);
    assert_eq!(app.state.items.len(), 1);
    let id = app.state.items[0].id;
    app.state.remove(id);
    assert!(app.state.items.is_empty());
}

#[test]
fn background_task_reports_status_without_blocking() {
    let mut app = TemplateApp::default();
    app.state.add("first").unwrap();
    let ctx = egui::Context::default();
    app.start_background_task(&ctx);
    for _ in 0..20 {
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| app.show(ui));
        output.textures_delta.clear();
        if app
            .bg_status
            .as_deref()
            .is_some_and(|s| s.contains("1 item"))
        {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    panic!("background task did not complete: {:?}", app.bg_status);
}
