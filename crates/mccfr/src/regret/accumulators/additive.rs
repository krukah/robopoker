use super::*;

/// A schedule that only ever sums and discounts, so that its accumulated regret has a mean.
pub trait Additive: RegretSchedule {
    /// What the first `visits` visits weigh together, where the last of them weighs one.
    fn mass(visits: u64) -> Accrual;
    /// The mean regret of a visit, by the weight the schedule gives each.
    fn mean(net: Accrual, visits: u64) -> Utility {
        (net / Self::mass(visits.max(1))) as Utility
    }
}
