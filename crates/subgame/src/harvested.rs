use crate::Reaped;
use mccfr::units::*;

/// What a solve learned at the decision it was for, over the visits it took to learn it.
#[derive(Debug, Clone)]
pub struct Harvested<E> {
    visits: u64,
    reaped: smallvec::SmallVec<[Reaped<E>; 8]>,
}

impl<E> Harvested<E>
where
    E: Copy,
{
    pub fn new<I>(visits: u64, reaped: I) -> Self
    where
        I: IntoIterator<Item = Reaped<E>>,
    {
        Self {
            visits,
            reaped: reaped.into_iter().collect(),
        }
    }

    pub fn visits(&self) -> u64 {
        self.visits
    }

    pub fn iter(&self) -> impl Iterator<Item = &Reaped<E>> {
        self.reaped.iter()
    }

    /// `Σ max(0, r)` over the edges' mean regrets.
    pub fn regret(&self) -> Utility {
        self.iter().map(|reaped| reaped.regret().max(0.0)).sum()
    }
}
