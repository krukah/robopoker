use mccfr::units::*;
use mccfr::*;

/// A blueprint as a solve starts from it: its average policy, as if one iteration had played it,
/// and no regret, since a training run's worth of that is more than a live solve could outweigh.
pub struct Frozen<'blueprint, P>(&'blueprint P);

impl<P> Copy for Frozen<'_, P> {}
impl<P> Clone for Frozen<'_, P> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<'blueprint, P> From<&'blueprint P> for Frozen<'blueprint, P> {
    fn from(profile: &'blueprint P) -> Self {
        Self(profile)
    }
}

impl<P> CfrSpec for Frozen<'_, P>
where
    P: Profile,
{
    type F = P::F;
}

impl<P> Profile for Frozen<'_, P>
where
    P: Profile,
{
    fn t(&self) -> usize {
        self.0.t()
    }

    fn sum_regret(&self) -> Utility {
        0.0
    }

    fn cum_weight(&self, info: &InfoOf<Self>, edge: &EdgeOf<Self>) -> Mass {
        Mass::from(self.0.averaged_policy(info, edge))
    }

    fn cum_regret(&self, _: &InfoOf<Self>, _: &EdgeOf<Self>) -> Accrual {
        0.0
    }

    fn cum_payoff(&self, info: &InfoOf<Self>, edge: &EdgeOf<Self>) -> Utility {
        self.0.cum_payoff(info, edge)
    }

    fn cum_visits(&self, _: &InfoOf<Self>, _: &EdgeOf<Self>) -> u64 {
        0
    }
}

impl<P> Clock for Frozen<'_, P>
where
    P: Clock,
{
    fn increment(&mut self) {}

    fn temperature(&self) -> Entropy {
        self.0.temperature()
    }

    fn smoothing(&self) -> Energy {
        self.0.smoothing()
    }

    fn curiosity(&self) -> Probability {
        self.0.curiosity()
    }
}
