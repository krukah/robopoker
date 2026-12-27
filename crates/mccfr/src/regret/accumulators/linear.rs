//! Linear CFR.

use super::*;

/// Discounts by `t/(t+1)` on visit `t`, so that each visit weighs in proportion to its number. The
/// regret an edge starts from weighs as much as one visit before the first.
#[derive(Debug, Clone, Copy, Default)]
pub struct LinearRegret;

impl RegretSchedule for LinearRegret {
    fn accumulate(accumulated: Accrual, immediate: Utility, visit: u64) -> Accrual {
        let t = visit as Accrual;
        accumulated * t / (t + 1.0) + Accrual::from(immediate)
    }
}

impl Additive for LinearRegret {
    /// `Σ (k+1)/(n+1)` over visits `k = 1..=n`.
    fn mass(visits: u64) -> Accrual {
        let n = visits as Accrual;
        n * (n + 3.0) / (2.0 * (n + 1.0))
    }
}
