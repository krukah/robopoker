use crate::units::*;

/// Probabilistic pruning parameters (see `PluribusSampling`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PruningHyperParams {
    threshold: Utility,
    explore: Probability,
    warmup: usize,
}

impl PruningHyperParams {
    pub fn new(threshold: Utility, explore: Probability, warmup: usize) -> Self {
        Self {
            threshold,
            explore,
            warmup,
        }
    }

    /// Regret floor below which actions are candidates for pruning.
    pub fn threshold(&self) -> Utility {
        self.threshold
    }

    /// Probability of sampling pruned actions anyway.
    pub fn explore(&self) -> Probability {
        self.explore
    }

    /// Warm-up epochs before pruning activates.
    pub fn warmup(&self) -> usize {
        self.warmup
    }
}

impl Default for PruningHyperParams {
    fn default() -> Self {
        Self {
            // In the game's own units of utility. Above the regret floor, so that a floored
            // action can recover through exploration.
            threshold: -3e5,
            // Probability of sampling pruned actions anyway.
            explore: 0.05,
            // Warm-up epochs before pruning activates.
            warmup: 16_384,
        }
    }
}

crate::hyperparams!(PruningHyperParams);
