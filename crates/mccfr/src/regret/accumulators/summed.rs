//! Vanilla CFR regret accumulation.

use super::*;

/// Adds immediate to accumulated regret with no discounting, so regrets can go
/// arbitrarily negative. The original CFR algorithm.
#[derive(Debug, Clone, Copy, Default)]
pub struct SummedRegret;

impl RegretSchedule for SummedRegret {
    fn accumulate(accumulated: Accrual, immediate: Utility, _: u64) -> Accrual {
        accumulated + Accrual::from(immediate)
    }

    fn floor() -> Utility {
        Utility::NEG_INFINITY
    }
}

impl Additive for SummedRegret {
    fn mass(visits: u64) -> Accrual {
        visits as Accrual
    }
}
