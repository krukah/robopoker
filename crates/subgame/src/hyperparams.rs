//! Hyperparameters for safe + depth-limited subgame solving.

use crate::depth::FrontierHyperParams;

/// Per-decision real-time refinement parameters, composing
/// [`FrontierHyperParams`] for the depth-limited leaf evaluation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SubgameHyperParams {
    timeout_ms: u64,
    visit_threshold: u32,
    frontier: FrontierHyperParams,
}

impl SubgameHyperParams {
    #[must_use]
    pub fn new(timeout_ms: u64, visit_threshold: u32, frontier: FrontierHyperParams) -> Self {
        Self {
            timeout_ms,
            visit_threshold,
            frontier,
        }
    }

    /// Time budget (ms) for real-time subgame solving per decision.
    #[must_use]
    pub fn timeout_ms(&self) -> u64 {
        self.timeout_ms
    }

    /// Per-edge visit count at which subgame's policy gets 50% weight.
    #[must_use]
    pub fn visit_threshold(&self) -> u32 {
        self.visit_threshold
    }

    /// Depth-limited frontier evaluation parameters.
    #[must_use]
    pub fn frontier(&self) -> &FrontierHyperParams {
        &self.frontier
    }
}

impl Default for SubgameHyperParams {
    fn default() -> Self {
        Self {
            // Time budget (ms) for real-time subgame solving per decision.
            timeout_ms: 5000,
            // Visit-count threshold at which subgame's policy gets 50% weight in the refined
            // extraction. Per-action weight: `w(a) = visits(a) / (visits(a) + V)`.
            visit_threshold: 1 << 18,
            frontier: FrontierHyperParams::default(),
        }
    }
}

pokerkit::hyperparams!(SubgameHyperParams);
