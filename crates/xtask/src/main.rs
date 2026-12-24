//! The static pages around the egui app, and the `cargo xtask` commands that build them.
#![allow(clippy::print_stdout, clippy::print_stderr)] // A command line tool.

use std::path::Path;
use std::process::ExitCode;

use shared::SITE;
use spodeian_site::build::html::render_page;
use spodeian_site::build::pipeline::Error;
use spodeian_site::build::xtask::{XtaskConfig, main_with};
use spodeian_site::manifest::{Block, Link, PageDef};

// The script sends share links made when `/` was the app on to `/app/`.
const HEAD: &str = "<script>if(location.hash.startsWith('#state='))location.replace('/app/'+location.hash)</script>\
    <link rel=\"stylesheet\" href=\"/kit.css\">\
    <link rel=\"icon\" type=\"image/svg+xml\" href=\"/favicon.svg\">";

/// Each page's content. A new page needs an entry in `SITE` and an arm here.
fn content(id: &str) -> &'static [Block] {
    match id {
        "home" => &[
            Block::Para(
                "One app for the browser and the desktop, with offline support and screen-reader access.",
            ),
            Block::Cta(Link {
                label: "Open the app",
                href: "/app/",
            }),
        ],
        "about" => &[Block::Para(
            "Rust, egui and, when you keep it, a small JSON API on a Cloudflare Worker.",
        )],
        "help" => &[
            Block::Heading("Keyboard"),
            Block::List(&[
                "Ctrl+K opens the command palette.",
                "Ctrl+Z and Ctrl+Y undo and redo.",
                "F11 hides everything but your content.",
            ]),
            Block::Heading("Display"),
            Block::Para(
                "The Display menu sets theme, motion, spacing and text size. They follow your system until you choose.",
            ),
        ],
        "privacy" => &[Block::Para(
            "Your items and display choices are kept in this browser. Nothing is sent to a server unless you call the API yourself.",
        )],
        _ => &[],
    }
}

fn render(page: &PageDef) -> Result<String, Error> {
    Ok(render_page(&SITE, page, HEAD, content(page.id)))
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
