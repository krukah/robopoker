//! Hyperparameters for safe + depth-limited subgame solving.

use crate::depth::FrontierHyperParams;

/// Per-decision real-time refinement parameters, composing
/// [`FrontierHyperParams`] for the depth-limited leaf evaluation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SubgameHyperParams {
    timeout_ms: u64,
    batch: usize,
    frontier: FrontierHyperParams,
}

impl SubgameHyperParams {
    pub fn new(timeout_ms: u64, batch: usize, frontier: FrontierHyperParams) -> Self {
        Self {
            timeout_ms,
            batch: batch.max(1),
            frontier,
        }
    }

    /// Time budget (ms) for real-time subgame solving per decision.
    pub fn timeout_ms(&self) -> u64 {
        self.timeout_ms
    }

    /// Trees grown in parallel against one strategy, then folded in together.
    pub fn batch(&self) -> usize {
        self.batch
    }

    /// Depth-limited frontier evaluation parameters.
    pub fn frontier(&self) -> &FrontierHyperParams {
        &self.frontier
    }
}

impl Default for SubgameHyperParams {
    fn default() -> Self {
        Self {
            // Time budget (ms) for real-time subgame solving per decision.
            timeout_ms: 5000,
            batch: 1 << 5,
            frontier: FrontierHyperParams::default(),
        }
    }
}

mccfr::hyperparams!(SubgameHyperParams);
