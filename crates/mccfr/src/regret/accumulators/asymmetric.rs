//! Asymmetric regret schedule (undiscounted positive, linear-decayed negative).

use super::*;

/// Positive regrets accumulate undiscounted; negative regrets decay toward zero by `t/(t+1)` on
/// visit `t`.
#[derive(Debug, Clone, Copy, Default)]
pub struct AsymmetricRegret;

impl RegretSchedule for AsymmetricRegret {
    fn accumulate(accumulated: Accrual, immediate: Utility, visit: u64) -> Accrual {
        if accumulated > 0.0 {
            accumulated + Accrual::from(immediate)
        } else {
            LinearRegret::accumulate(accumulated, immediate, visit)
        }
    }
}
