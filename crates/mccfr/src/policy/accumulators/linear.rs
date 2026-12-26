//! Linear weighting scheme.

use super::*;

/// Weights each iteration proportionally to its iteration number.
#[derive(Debug, Clone, Copy, Default)]
pub struct LinearWeight;

impl WeightSchedule for LinearWeight {
    fn accumulate(accumulated: Mass, immediate: Probability, epoch: usize) -> Mass {
        let t = epoch as Mass;
        accumulated + Mass::from(immediate) * t
    }
}
