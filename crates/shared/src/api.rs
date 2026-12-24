//! HTTP API contract shared by the server (`crates/api`) and any client.
//!
//! Keeping request and response types here means the server and the web app cannot drift
//! apart: a renamed field fails to compile on both sides instead of failing at runtime.

use serde::{Deserialize, Serialize};

use crate::models::{InvalidItem, Item, check_title};

/// Largest request body the API accepts, in bytes. Room for [`MAX_ITEMS`] typical items.
pub const MAX_BODY_BYTES: usize = 512 * 1024;

/// Largest number of items one request may carry.
pub const MAX_ITEMS: usize = 1_000;

/// Response of `GET /api/health`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HealthResponse {
    /// Always `"ok"` when the service answers.
    pub status: String,
    /// Workspace version of the deployed build.
    pub version: String,
    /// Deployment environment (the `ENVIRONMENT` variable in `wrangler.toml`).
    pub environment: String,
    /// `live` or `preview` (the `API_MODE` variable); `xtask deploy` checks it.
    pub mode: String,
    /// The routes this Worker serves.
    pub routes: Vec<String>,
}

/// Body of `POST /api/items/summary`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SummaryRequest {
    /// The items to count.
    pub items: Vec<Item>,
}

/// Response of `POST /api/items/summary`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemSummary {
    /// Number of items.
    pub total: usize,
    /// Number of finished items.
    pub done: usize,
}

/// Why a request's items were refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum InvalidItems {
    /// More than [`MAX_ITEMS`].
    #[error("too many items (limit {MAX_ITEMS})")]
    TooMany,
    /// The item at `index` shares its id with an earlier one.
    #[error("items[{index}].id is a duplicate")]
    DuplicateId {
        /// Position in the request.
        index: usize,
    },
    /// The item at `index` breaks a rule of [`check_title`].
    #[error("items[{index}]: {reason}")]
    Item {
        /// Position in the request.
        index: usize,
        /// The broken rule.
        reason: InvalidItem,
    },
}

/// Checks `items` against the API limits and the model's rules, and counts them.
///
/// # Errors
/// [`InvalidItems`] for the first rule broken.
pub fn summarize(items: &[Item]) -> Result<ItemSummary, InvalidItems> {
    if items.len() > MAX_ITEMS {
        return Err(InvalidItems::TooMany);
    }
    let mut seen = std::collections::HashSet::with_capacity(items.len());
    for (index, item) in items.iter().enumerate() {
        check_title(&item.title).map_err(|reason| InvalidItems::Item { index, reason })?;
        if !seen.insert(item.id) {
            return Err(InvalidItems::DuplicateId { index });
        }
    }
    Ok(ItemSummary {
        total: items.len(),
        done: items.iter().filter(|item| item.done).count(),
    })
}

/// Error body in the RFC 9457 "problem details" format (`application/problem+json`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Problem {
    /// URI reference naming the problem type (`about:blank` when the status says it all).
    #[serde(rename = "type")]
    pub kind: String,
    /// Short summary of the problem type.
    pub title: String,
    /// HTTP status code.
    pub status: u16,
    /// Explanation of this occurrence.
    pub detail: String,
}
