//! Quadratic weighting scheme.

use super::*;
use crate::ToFloat;

/// Weights each iteration by the square of its iteration number.
#[derive(Debug, Clone, Copy, Default)]
pub struct QuadraticWeight;

impl WeightSchedule for QuadraticWeight {
    fn accumulate(accumulated: Probability, immediate: Probability, epoch: usize) -> Probability {
        let t = epoch.to_f32();
        accumulated + immediate * t * t
    }
}
