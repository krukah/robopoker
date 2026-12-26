//! Constant weighting scheme.

use super::*;

/// Weights all iterations equally.
#[derive(Debug, Clone, Copy, Default)]
pub struct ConstantWeight;

impl WeightSchedule for ConstantWeight {
    fn accumulate(accumulated: Mass, immediate: Probability, _: usize) -> Mass {
        accumulated + Mass::from(immediate)
    }
}
