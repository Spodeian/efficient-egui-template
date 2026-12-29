//! Basic app metadata shared between desktop and web targets.

/// Public app metadata. Replace these values for your own project.
pub struct SiteInfo {
    /// Short stable identifier used for storage keys.
    pub id: &'static str,
    /// Human-facing app title.
    pub name: &'static str,
    /// Short summary description.
    pub description: &'static str,
}

/// Default metadata for this template.
pub const SITE: SiteInfo = SiteInfo {
    id: "{{project-name}}",
    name: "Serverless & Desktop egui Template",
    description: "A standalone Rust and egui starter for offline-first browser, desktop, and mobile apps.",
};
