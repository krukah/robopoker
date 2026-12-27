use super::*;

/// How accumulated regret is updated — the choice that names the CFR variant.
///
/// `visit` numbers the info set's own updates from one. A discount must count those, not epochs: a
/// tree reaches few info sets, and one that skips an epoch skips that epoch's discount.
pub trait RegretSchedule {
    /// Raw regret accumulation before floor.
    fn accumulate(net: Accrual, new: Utility, visit: u64) -> Accrual;
    /// Floored regret accumulation (never below `floor()`).
    fn gain(net: Accrual, new: Utility, visit: u64) -> Accrual {
        Self::accumulate(net, new, visit).max(Accrual::from(Self::floor()))
    }

    /// Returns the regret floor (minimum regret value).
    fn floor() -> Utility {
        crate::TrainingHyperParams::get().regret_min()
    }
}
