use crate::*;

/// Write access to CFR strategy data: folds a batch of updates into what is accumulated so far.
/// Every implementation folds through [`Shard`], which alone knows how one update lands.
pub trait Storage: CfrSpec {
    fn absorb<R, W>(&mut self, updates: Batch<Self::F>)
    where
        R: RegretSchedule,
        W: WeightSchedule;
}
