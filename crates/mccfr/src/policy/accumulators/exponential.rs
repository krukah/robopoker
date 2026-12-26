//! Exponential weighting scheme.

use super::*;

/// Discounts prior weight by a fixed decay rate each epoch.
#[derive(Debug, Clone, Copy, Default)]
pub struct ExponentialWeight;

impl ExponentialWeight {
    const DECAY: Mass = 0.9999;
}

impl WeightSchedule for ExponentialWeight {
    fn accumulate(accumulated: Mass, immediate: Probability, _: usize) -> Mass {
        accumulated * Self::DECAY + Mass::from(immediate)
    }
}
