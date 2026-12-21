use pokerkit::*;

/// Initial regret seed weights (warmstart bias).
///
/// Weights, not probabilities — only ratios matter. Read by
/// [`crate::Edge::regret`] when seeding CFR warmstart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BiasHyperParams {
    folds: Utility,
    raise: Utility,
    shove: Utility,
    other: Utility,
}

impl BiasHyperParams {
    #[must_use]
    pub fn new(folds: Utility, raise: Utility, shove: Utility, other: Utility) -> Self {
        Self {
            folds,
            raise,
            shove,
            other,
        }
    }

    /// Initial regret weight for fold actions.
    #[must_use]
    pub fn folds(&self) -> Utility {
        self.folds
    }

    /// Initial regret weight for sized raise actions (per-action).
    #[must_use]
    pub fn raise(&self) -> Utility {
        self.raise
    }

    /// Initial regret weight for the all-in (Shove) edge.
    /// Separate from `raise()` so warmstart can bias against jamming
    /// without affecting normal raise frequencies.
    #[must_use]
    pub fn shove(&self) -> Utility {
        self.shove
    }

    /// Initial regret weight for call/check actions.
    #[must_use]
    pub fn other(&self) -> Utility {
        self.other
    }
}

impl Default for BiasHyperParams {
    fn default() -> Self {
        // Scaled two orders of magnitude above per-visit regret swings so the warmstart
        // persists for ~hundreds of visits instead of being washed out on the first update.
        Self {
            folds: 100.0,
            raise: 10.0,
            shove: 0.0,
            other: 50.0,
        }
    }
}

pokerkit::hyperparams!(BiasHyperParams);
