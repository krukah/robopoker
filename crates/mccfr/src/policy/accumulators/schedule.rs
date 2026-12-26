use super::*;

/// How each iteration's strategy is weighted into the running average.
pub trait WeightSchedule {
    /// Raw accumulation before epsilon floor.
    fn accumulate(net: Mass, new: Probability, epoch: usize) -> Mass;
    /// Floored accumulation (never below EPSILON).
    fn learn(net: Mass, new: Probability, epoch: usize) -> Mass {
        Self::accumulate(net, new, epoch).max(Mass::from(EPSILON))
    }
}
