//! Linear weighting scheme.

use super::*;
use crate::ToFloat;

/// Weights each iteration proportionally to its iteration number.
#[derive(Debug, Clone, Copy, Default)]
pub struct LinearWeight;

impl WeightSchedule for LinearWeight {
    fn accumulate(accumulated: Probability, immediate: Probability, epoch: usize) -> Probability {
        let t = epoch.to_f32();
        accumulated + immediate * t
    }
}
