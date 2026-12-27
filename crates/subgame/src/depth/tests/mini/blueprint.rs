use super::*;
use mccfr::units::*;
use mccfr::*;

/// Every action played alike.
pub struct MiniBlueprint<const P: usize>;

impl<const P: usize> CfrSpec for MiniBlueprint<P> {
    type F = MiniInfo<P>;
}

impl<const P: usize> Profile for MiniBlueprint<P> {
    fn t(&self) -> usize {
        1
    }

    fn sum_regret(&self) -> Utility {
        0.0
    }

    fn cum_weight(&self, _: &InfoOf<Self>, _: &EdgeOf<Self>) -> Mass {
        1.0
    }

    fn cum_regret(&self, _: &InfoOf<Self>, _: &EdgeOf<Self>) -> Accrual {
        1.0
    }

    fn cum_payoff(&self, _: &InfoOf<Self>, _: &EdgeOf<Self>) -> Utility {
        0.5
    }

    fn cum_visits(&self, _: &InfoOf<Self>, _: &EdgeOf<Self>) -> u64 {
        1
    }
}

impl<const P: usize> Clock for MiniBlueprint<P> {
    fn increment(&mut self) {}
}
