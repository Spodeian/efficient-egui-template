//! The app's saved state, and the rules the app and the API both apply to it.

use serde::{Deserialize, Serialize};
use spodeian_persist::StoreState;

/// Longest item title, in characters.
pub const MAX_TITLE_CHARS: usize = 200;

/// Why an item was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum InvalidItem {
    /// The title is empty or only spaces.
    #[error("the title must not be empty")]
    EmptyTitle,
    /// The title is longer than [`MAX_TITLE_CHARS`].
    #[error("the title must be at most {MAX_TITLE_CHARS} characters")]
    LongTitle,
}

/// Returns `title` without surrounding spaces, if it may name an item.
///
/// # Errors
/// [`InvalidItem`] when the title is empty or too long.
pub fn check_title(title: &str) -> Result<&str, InvalidItem> {
    let title = title.trim();
    if title.is_empty() {
        Err(InvalidItem::EmptyTitle)
    } else if title.chars().count() > MAX_TITLE_CHARS {
        Err(InvalidItem::LongTitle)
    } else {
        Ok(title)
    }
}

/// One entry in the list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    /// Unique within the list.
    pub id: u64,
    /// What the item says.
    pub title: String,
    /// Whether it is finished.
    #[serde(default)]
    pub done: bool,
}

/// Everything the app saves. Give a new field `#[serde(default)]` behaviour (the struct
/// already does), and raise [`StoreState::SCHEMA`] when old data needs converting.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppState {
    /// The list, oldest first.
    pub items: Vec<Item>,
}

impl StoreState for AppState {
    const SCHEMA: u32 = 1;
}

impl AppState {
    /// Adds an item at the end.
    ///
    /// # Errors
    /// [`InvalidItem`] when `title` breaks a rule of [`check_title`].
    pub fn add(&mut self, title: &str) -> Result<(), InvalidItem> {
        let title = check_title(title)?.to_owned();
        let id = self.items.iter().map(|item| item.id).max().unwrap_or(0);
        self.items.push(Item {
            id: id.saturating_add(1),
            title,
            done: false,
        });
        Ok(())
    }

    /// Removes the item with `id`, if there is one.
    pub fn remove(&mut self, id: u64) {
        self.items.retain(|item| item.id != id);
    }
}
