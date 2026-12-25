//! The static pages around the egui app, and the `cargo xtask` commands that build them.
#![allow(clippy::print_stdout, clippy::print_stderr)] // A command line tool.

use std::path::Path;
use std::process::ExitCode;

use shared::SITE;
use spodeian_site::build::html::render_page;
use spodeian_site::build::pipeline::Error;
use spodeian_site::build::xtask::{XtaskConfig, main_with};
use spodeian_site::manifest::{Block, Link, PageDef};

const HEAD: &str = "<link rel=\"stylesheet\" href=\"/kit.css\">\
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
            Block::Heading("The list"),
            Block::Para("Type a title and press Enter to add an item. Tick it when it is done."),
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

/// Renders a page from its content.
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
