#![allow(dead_code)]

/// Accumulated strategy weight: the running sum the average policy is normalized from.
///
/// Wider than [`Probability`](super::Probability) because it is a sum over billions of
/// iterations. An f32 sum stops absorbing an increment once it exceeds 2^24 times that
/// increment, so a hot infoset's dominant edges freeze while its rarer edges keep growing
/// and the average policy drifts toward uniform.
pub type Mass = f64;
