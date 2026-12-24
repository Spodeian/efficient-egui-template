//! What the app, the API and the static pages share: the saved state, the HTTP contract and
//! the site manifest.
#![deny(missing_docs)]

pub mod api;
pub mod models;
pub mod site;

pub use models::{AppState, InvalidItem, Item, MAX_TITLE_CHARS, check_title};
pub use site::SITE;
