//! The site's manifest: what `cargo xtask build` renders, and what the app shares with it.

use spodeian_site::manifest::{
    Brand, EguiSurface, Link, LinkGroup, Mount, Nav, PageDef, SiteManifest, page,
};

const PAGES: &[PageDef] = &[
    page(
        "home",
        "/",
        "Home",
        "A Rust and egui template for offline-first apps that run in the browser and on the desktop.",
    )
    .sitemap("1.0"),
    page("about", "/about", "About", "What this template is made of: Rust, egui, and an optional JSON API on a Cloudflare Worker.")
        .nav(Nav::Primary)
        .sitemap("0.6"),
    page(
        "help",
        "/help",
        "Help",
        "Keyboard shortcuts, and how to set the theme, motion, spacing and text size of the app.",
    )
    .nav(Nav::Primary)
    .sitemap("0.6"),
    page(
        "privacy",
        "/privacy",
        "Privacy",
        "What this site stores on your device, what leaves it, and how to remove what it keeps.",
    )
    .nav(Nav::FooterOnly)
    .sitemap("0.3"),
];

/// The one description of this site. Change the brand, address and pages here.
pub static SITE: SiteManifest = SiteManifest {
    id: "egui-template",
    brand: Brand {
        name: "Serverless & Desktop Template",
        ..Brand::EMPTY
    },
    // Your domain: canonical links and the sitemap are built from it.
    base_url: "https://serverless-desktop-template.example",
    pages: PAGES,
    footer: &[LinkGroup {
        title: "App",
        links: &[Link {
            label: "Open the app",
            href: "/app/",
        }],
    }],
    egui: &[EguiSurface {
        name: "app",
        mount: Mount::Page("/app/"),
        fallback: "The app needs JavaScript and WebAssembly.",
    }],
    ..SiteManifest::DEFAULTS
};
const _: () = SITE.validate();
