use serde::{Deserialize, Serialize};

/// The route that produced an [`crate::ApiSolved`]: the blueprint lookup, or a live re-solve.
/// Dirac lives off-wire — it's a client-side post-process.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Blueprint,
    Full,
}

impl Kind {
    /// Wire-format label, also used as the route segment and the FE
    /// provenance strip. Single source of truth so client and server
    /// agree.
    pub fn label(self) -> &'static str {
        match self {
            Self::Blueprint => "blueprint",
            Self::Full => "full",
        }
    }
}
