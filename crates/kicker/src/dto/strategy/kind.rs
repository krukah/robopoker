use serde::{Deserialize, Serialize};

/// The route that produced an [`crate::ApiSolved`]: the blueprint lookup, or a live re-solve.
/// Dirac lives off-wire — it's a client-side post-process.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Blueprint,
    Solve,
}
