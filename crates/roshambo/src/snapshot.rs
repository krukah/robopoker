use crate::simplex::Simplex;
use mccfr::units::*;

/// Per-player snapshot of CFR state at a given epoch.
pub struct Snapshot {
    epoch: usize,
    iterated: Simplex,
    averaged: Simplex,
    regrets: [Accrual; 3],
    weights: [Mass; 3],
    payoffs: [Utility; 3],
    visits: [u64; 3],
}

impl Snapshot {
    pub fn new(
        epoch: usize,
        iterated: Simplex,
        averaged: Simplex,
        regrets: [Accrual; 3],
        weights: [Mass; 3],
        payoffs: [Utility; 3],
        visits: [u64; 3],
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

    pub fn epoch(&self) -> usize {
        self.epoch
    }

    pub fn iterated(&self) -> &Simplex {
        &self.iterated
    }

    pub fn averaged(&self) -> &Simplex {
        &self.averaged
    }

    pub fn regrets(&self) -> &[Accrual; 3] {
        &self.regrets
    }

    pub fn weights(&self) -> &[Mass; 3] {
        &self.weights
    }

    pub fn payoffs(&self) -> &[Utility; 3] {
        &self.payoffs
    }

    pub fn visits(&self) -> &[u64; 3] {
        &self.visits
    }
}

impl Snapshot {}
