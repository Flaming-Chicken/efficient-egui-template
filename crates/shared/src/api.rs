//! HTTP API contract shared by the server (`crates/api`) and any client.
//!
//! Keeping request and response types here means the server and the web app cannot drift
//! apart: a renamed field fails to compile on both sides instead of failing at runtime.

use serde::{Deserialize, Serialize};

use crate::models::ItemCollection;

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
}

/// Response of `POST /api/items/summary`: aggregate figures for a collection.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ItemSummary {
    /// Number of items.
    pub total: usize,
    /// Number of completed items.
    pub completed: usize,
    /// Number of items still open.
    pub pending: usize,
    /// Open items with high or critical priority.
    pub high_priority_pending: usize,
    /// Completed share in `0.0..=1.0` (`0.0` for an empty collection).
    pub completion_ratio: f32,
    /// Item counts by priority: critical, high, medium, low.
    pub by_priority: [usize; 4],
}

impl From<&ItemCollection> for ItemSummary {
    fn from(collection: &ItemCollection) -> Self {
        Self {
            total: collection.total_count(),
            completed: collection.completed_count(),
            pending: collection.pending_count(),
            high_priority_pending: collection.high_priority_count(),
            completion_ratio: collection.completion_ratio(),
            by_priority: collection.priority_counts(),
        }
    }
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

/// Checks a collection against the API limits and the model's own rules.
///
/// # Errors
/// Returns a human-readable reason for the first rule the collection breaks.
pub fn validate_collection(collection: &ItemCollection) -> Result<(), String> {
    if collection.items.len() > MAX_ITEMS {
        return Err(format!(
            "too many items: {} (limit {MAX_ITEMS})",
            collection.items.len()
        ));
    }
    let mut seen = std::collections::HashSet::with_capacity(collection.items.len());
    for (index, item) in collection.items.iter().enumerate() {
        if item.id.trim().is_empty() {
            return Err(format!("items[{index}].id must not be empty"));
        }
        if item.title.trim().is_empty() {
            return Err(format!("items[{index}].title must not be empty"));
        }
        if !seen.insert(item.id.as_str()) {
            return Err(format!("items[{index}].id \"{}\" is a duplicate", item.id));
        }
    }
    Ok(())
}
