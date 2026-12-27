//! Discounted CFR regret schedule (DCFR, α=1.5, β=0.5).

use super::*;

/// Discounts positive regret by `t^α/(t^α+1)` on visit `t`, and negative regret by `t^β/(t^β+1)`:
/// the defaults that Brown & Sandholm recommend in "Solving Imperfect-Information Games via
/// Discounted Regret Minimization" (AAAI 2019). Pluribus used [`LinearRegret`].
#[derive(Debug, Clone, Copy, Default)]
pub struct DiscountedRegret;

impl DiscountedRegret {
    const ALPHA: Accrual = 1.5;
    const BETA: Accrual = 0.5;
}

impl RegretSchedule for DiscountedRegret {
    fn accumulate(accumulated: Accrual, immediate: Utility, visit: u64) -> Accrual {
        let x = (visit as Accrual).powf(if accumulated > 0.0 { Self::ALPHA } else { Self::BETA });
        accumulated * x / (x + 1.0) + Accrual::from(immediate)
    }
}
