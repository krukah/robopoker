use crate::simplex::Simplex;
use pokerkit::*;

/// Per-player snapshot of CFR state at a given epoch.
pub struct Snapshot {
    epoch: usize,
    iterated: Simplex,
    averaged: Simplex,
    regrets: [Utility; 3],
    weights: [Probability; 3],
    payoffs: [Utility; 3],
    visits: [u32; 3],
}
impl Snapshot {
    #[must_use]
    pub fn new(
        epoch: usize,
        iterated: Simplex,
        averaged: Simplex,
        regrets: [Utility; 3],
        weights: [Probability; 3],
        payoffs: [Utility; 3],
        visits: [u32; 3],
    ) -> Self {
        Self {
            epoch,
            iterated,
            averaged,
            regrets,
            weights,
            payoffs,
            visits,
        }
    }

    #[must_use]
    pub fn epoch(&self) -> usize {
        self.epoch
    }

    #[must_use]
    pub fn iterated(&self) -> &Simplex {
        &self.iterated
    }

    #[must_use]
    pub fn averaged(&self) -> &Simplex {
        &self.averaged
    }

    #[must_use]
    pub fn regrets(&self) -> &[Utility; 3] {
        &self.regrets
    }

    #[must_use]
    pub fn weights(&self) -> &[Probability; 3] {
        &self.weights
    }

    #[must_use]
    pub fn payoffs(&self) -> &[Utility; 3] {
        &self.payoffs
    }

    #[must_use]
    pub fn visits(&self) -> &[u32; 3] {
        &self.visits
    }
}

impl Snapshot {}
