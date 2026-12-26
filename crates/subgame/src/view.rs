use crate::*;
use mccfr::units::*;
use mccfr::*;

/// A frozen blueprint read through a [`Lens`], as a solve starts from it: its average policy, as
/// if one iteration had played it, and no regret, since a training run's worth of that is more
/// than a live solve could outweigh.
pub struct View<'blueprint, P, L> {
    inner: &'blueprint P,
    lens: std::marker::PhantomData<fn() -> L>,
}

impl<P, L> Copy for View<'_, P, L> {}
impl<P, L> Clone for View<'_, P, L> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<'blueprint, P, L> View<'blueprint, P, L> {
    pub fn new(inner: &'blueprint P) -> Self {
        Self {
            inner,
            lens: std::marker::PhantomData,
        }
    }

    pub fn inner(&self) -> &'blueprint P {
        self.inner
    }
}

impl<P, L> CfrSpec for View<'_, P, L>
where
    P: Profile,
    L: Lens<Inner = P::F>,
{
    type F = L::Outer;
}

impl<P, L> Profile for View<'_, P, L>
where
    P: Profile,
    L: Lens<Inner = P::F>,
{
    fn t(&self) -> usize {
        self.inner().t()
    }

    fn sum_regret(&self) -> Utility {
        0.0
    }

    fn cum_weight(&self, info: &InfoOf<Self>, edge: &EdgeOf<Self>) -> Mass {
        L::edge(*edge).map_or(0.0, |ref edge| Mass::from(self.inner().averaged_policy(&L::info(*info), edge)))
    }

    fn cum_regret(&self, _: &InfoOf<Self>, _: &EdgeOf<Self>) -> Accrual {
        0.0
    }

    fn cum_payoff(&self, info: &InfoOf<Self>, edge: &EdgeOf<Self>) -> Utility {
        L::edge(*edge).map_or(0.0, |ref edge| self.inner().cum_payoff(&L::info(*info), edge))
    }

    fn cum_visits(&self, _: &InfoOf<Self>, _: &EdgeOf<Self>) -> u64 {
        0
    }
}

impl<P, L> Clock for View<'_, P, L>
where
    P: Clock,
    L: Lens<Inner = P::F>,
{
    fn increment(&mut self) {}

    fn temperature(&self) -> Entropy {
        self.inner().temperature()
    }

    fn smoothing(&self) -> Energy {
        self.inner().smoothing()
    }

    fn curiosity(&self) -> Probability {
        self.inner().curiosity()
    }
}
