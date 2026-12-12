//! The static pages around the egui app, and the `cargo xtask` commands that build them.

use std::path::Path;
use std::process::ExitCode;

use leptos::prelude::*;
use shared::SITE;
use spodeian_leptos_ui::site::{PageMeta, SiteShell, render_document};
use spodeian_site::build::pipeline::Error;
use spodeian_site::build::xtask::{XtaskConfig, main_with};
use spodeian_site::manifest::PageDef;

// The script sends share links made when `/` was the app on to `/app/`.
const HEAD: &str = "<script>if(location.hash.startsWith('#state='))location.replace('/app/'+location.hash)</script>\
    <link rel=\"stylesheet\" href=\"/kit.css\">\
    <link rel=\"icon\" type=\"image/svg+xml\" href=\"/favicon.svg\">";

/// Each page's content. A new page needs an entry in `SITE` and an arm here.
fn content(id: &str) -> AnyView {
    match id {
        "home" => view! {
            <p>"One app for the browser and the desktop, with offline support and screen-reader access."</p>
            <p><a href="/app/">"Open the app"</a></p>
        }
        .into_any(),
        "about" => view! {
            <p>"Rust, egui and, when you keep it, a small JSON API on a Cloudflare Worker."</p>
        }
        .into_any(),
        "help" => view! {
            <h2>"Keyboard"</h2>
            <ul>
                <li>"Ctrl+K opens the command palette."</li>
                <li>"Ctrl+Z and Ctrl+Y undo and redo."</li>
                <li>"F11 hides everything but your content."</li>
            </ul>
            <h2>"Display"</h2>
            <p>"The Display menu sets theme, motion, spacing and text size. They follow your system until you choose."</p>
        }
        .into_any(),
        "privacy" => view! {
            <p>"Your items and display choices are kept in this browser. Nothing is sent to a server unless you call the API yourself."</p>
        }
        .into_any(),
        _ => ().into_any(),
    }
}

fn render(page: &PageDef) -> Result<String, Error> {
    // The renderer is handed a copy; the components borrow the manifest's own entry.
    let id = page.id;
    Ok(render_document(&SITE, HEAD, move || {
        SITE.pages.iter().find(|p| p.id == id).map(|page| {
            view! {
                <SiteShell site=&SITE current=page.path.to_string()>
                    <PageMeta site=&SITE page=page />
                    <h1>{page.title}</h1>
                    <p>{page.description}</p>
                    {content(page.id)}
                </SiteShell>
            }
        })
    }))
}

fn main() -> ExitCode {
    // Two levels up from `crates/xtask`. Plain parents, because Trunk compares paths literally.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = root.parent().and_then(Path::parent).unwrap_or(root);
    match main_with(&XtaskConfig::new(root, &SITE, &[]), render) {
        Ok(message) => {
            println!("{message}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
