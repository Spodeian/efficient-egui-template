use app::{TemplateApp, store_options};
use eframe::egui;
use std::path::PathBuf;

/// A folder of its own for one test, emptied first.
fn data_dir(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("egui-template-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn open(dir: &std::path::Path) -> TemplateApp {
    TemplateApp::open(&egui::Context::default(), store_options().with_dir(dir))
}

fn frame(app: &mut TemplateApp) {
    let ctx = egui::Context::default();
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| app.show(ui));
    // Nothing here paints.
    output.textures_delta.clear();
}

#[test]
fn a_saved_list_is_there_on_the_next_start() {
    let dir = data_dir("reload");
    let mut app = open(&dir);
    app.state.add("kept").unwrap();
    app.save_state();
    frame(&mut app);
    assert_eq!(app.error(), None);

    assert_eq!(open(&dir).state, app.state);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn unreadable_data_is_reported_and_not_written_over() {
    let dir = data_dir("broken");
    open(&dir).save_state();
    // The one file there is the state; its name follows the project's.
    let file = std::fs::read_dir(&dir)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    std::fs::write(&file, "{broken").unwrap();

    let mut app = open(&dir);
    assert!(app.error().unwrap().contains("could not be read"));
    app.save_state();
    frame(&mut app);
    assert!(app.error().unwrap().contains("Not saved"));
    assert_eq!(std::fs::read_to_string(file).unwrap(), "{broken");
    let _ = std::fs::remove_dir_all(dir);
}
