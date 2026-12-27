use crate::*;
use mccfr::units::*;
use mccfr::*;

/// A profile read through a [`Lens`], which only relabels it.
pub struct View<V, L> {
    inner: V,
    lens: std::marker::PhantomData<fn() -> L>,
}

impl<V, L> Copy for View<V, L> where V: Copy {}
impl<V, L> Clone for View<V, L>
where
    V: Copy,
{
    fn clone(&self) -> Self {
        *self
    }
}

impl<V, L> View<V, L> {
    pub fn new(inner: V) -> Self {
        Self {
            inner,
            lens: std::marker::PhantomData,
        }
    }

    fn inner(&self) -> &V {
        &self.inner
    }
}

impl<V, L> CfrSpec for View<V, L>
where
    V: Profile,
    L: Lens<Inner = V::F>,
{
    type F = L::Outer;
}

impl<V, L> Profile for View<V, L>
where
    V: Profile,
    L: Lens<Inner = V::F>,
{
    fn t(&self) -> usize {
        self.inner().t()
    }

    fn sum_regret(&self) -> Utility {
        self.inner().sum_regret()
    }

    fn cum_weight(&self, info: &InfoOf<Self>, edge: &EdgeOf<Self>) -> Mass {
        L::edge(*edge).map_or(0.0, |ref edge| self.inner().cum_weight(&L::info(*info), edge))
    }

    fn cum_regret(&self, info: &InfoOf<Self>, edge: &EdgeOf<Self>) -> Accrual {
        L::edge(*edge).map_or(0.0, |ref edge| self.inner().cum_regret(&L::info(*info), edge))
    }

    fn cum_payoff(&self, info: &InfoOf<Self>, edge: &EdgeOf<Self>) -> Utility {
        L::edge(*edge).map_or(0.0, |ref edge| self.inner().cum_payoff(&L::info(*info), edge))
    }

    fn cum_visits(&self, info: &InfoOf<Self>, edge: &EdgeOf<Self>) -> u64 {
        L::edge(*edge).map_or(0, |ref edge| self.inner().cum_visits(&L::info(*info), edge))
    }
}

impl<V, L> Clock for View<V, L>
where
    V: Clock,
    L: Lens<Inner = V::F>,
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
