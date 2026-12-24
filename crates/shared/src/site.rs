//! The site's manifest: what the build renders, and what the app shares with it.

use spodeian_site::manifest::{Brand, Link, LinkGroup, PageDef, SiteManifest, page};
// {%- if include_xtask %}
use spodeian_site::manifest::{EguiSurface, Mount, Nav};
// {%- endif %}

// Without the kit's xtask nothing builds pages around the app, so the app is the whole site.
const XTASK: bool = !matches!("{{include_xtask}}".as_bytes(), b"false");
const APP: &str = if XTASK { "/app/" } else { "/" };

const PAGES: &[PageDef] = &[
    page(
        "home",
        "/",
        "Home",
        "A Rust and egui template for offline-first apps that run in the browser and on the desktop.",
    )
    .sitemap("1.0"),
    // {%- if include_xtask %}
    page("about", "/about", "About", "What this template is made of: Rust, egui, and an optional JSON API on a Cloudflare Worker.")
        .nav(Nav::Primary)
        .sitemap("0.6"),
    page(
        "help",
        "/help",
        "Help",
        "How to use the list, and how to set the theme, motion, spacing and text size of the app.",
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
    // {%- endif %}
];

/// The one description of this site. Change the brand, address and pages here.
pub const SITE: SiteManifest = SiteManifest {
    // Names the saved data, so no two projects share it.
    id: "{{project-name}}",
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
            href: APP,
        }],
    }],
    // {%- if include_xtask %}
    egui: &[EguiSurface {
        name: "app",
        mount: Mount::Page("/app/"),
        fallback: "The app needs JavaScript and WebAssembly.",
    }],
    // {%- endif %}
    ..SiteManifest::DEFAULTS
};
const _: () = SITE.validate();
