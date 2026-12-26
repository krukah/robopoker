//! Quadratic weighting scheme.

use super::*;

/// Weights each iteration by the square of its iteration number.
#[derive(Debug, Clone, Copy, Default)]
pub struct QuadraticWeight;

impl WeightSchedule for QuadraticWeight {
    fn accumulate(accumulated: Mass, immediate: Probability, epoch: usize) -> Mass {
        let t = epoch as Mass;
        accumulated + Mass::from(immediate) * t * t
    }
}
