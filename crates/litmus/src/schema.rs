//! Serde types for `scenarios.json`.
//!
//! Mirrors the v4 compositional schema: top-level `hands` / `histories` /
//! `categories` libraries, plus `tests` (concrete cases) and `families`
//! (matrix templates that expand to multiple cases).

use super::*;

/// Namespace for the schema routines.
pub struct Schema;

impl Schema {
    /// Load and parse `scenarios.json` from a path.
    pub fn load(path: &std::path::Path) -> Result<Scenarios, LitmusError> {
        std::fs::read_to_string(path)
            .map_err(|source| LitmusError::Read {
                path: path.to_path_buf(),
                source,
            })
            .and_then(|text| {
                serde_json::from_str(&text).map_err(|source| LitmusError::Schema {
                    path: path.to_path_buf(),
                    source,
                })
            })
    }
}
