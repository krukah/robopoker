use super::*;

/// How accumulated regret is updated — the choice that names the CFR variant.
pub trait RegretSchedule {
    /// Raw regret accumulation before floor.
    fn accumulate(net: Accrual, new: Utility, epoch: usize) -> Accrual;
    /// Floored regret accumulation (never below `floor()`).
    fn gain(net: Accrual, new: Utility, epoch: usize) -> Accrual {
        Self::accumulate(net, new, epoch).max(Accrual::from(Self::floor()))
    }

    /// Returns the regret floor (minimum regret value).
    fn floor() -> Utility {
        crate::TrainingHyperParams::get().regret_min()
    }
}
