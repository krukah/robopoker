//! Per-edge scalar vectors, tagged by meaning.
use crate::units::Probability;
use crate::*;

/// A vector of per-edge scalars, tagged by what the numbers *mean*. A menu of ordinary length is
/// held inline, off the heap.
///
/// Regret increments and strategy distributions have the same shape, and both used to be spelled
/// `Policy<E>` — so passing one where the other was expected type-checked silently. The
/// [`Meaning`] marker makes it a compile error.
#[derive(Debug, Clone, PartialEq)]
pub struct Over<E, K>(smallvec::SmallVec<[Scored<E>; 8]>, std::marker::PhantomData<K>)
where
    E: CfrEdge,
    K: Meaning;

impl<E, K> Default for Over<E, K>
where
    E: CfrEdge,
    K: Meaning,
{
    fn default() -> Self {
        std::iter::empty().collect()
    }
}

impl<E, K> Over<E, K>
where
    E: CfrEdge,
    K: Meaning,
{
    pub fn total(&self) -> Probability {
        self.iter().map(|Scored(_, score)| score).sum()
    }

    /// Adds to `edge`'s scalar, which starts at zero.
    pub fn accumulate(&mut self, edge: E, score: Probability) {
        match self.0.iter_mut().find(|Scored(e, _)| *e == edge) {
            Some(Scored(_, total)) => *total += score,
            None => self.0.push(Scored(edge, score)),
        }
    }
}

impl<E> Over<E, Policy>
where
    E: CfrEdge,
{
    /// Scales to sum to 1.
    #[must_use]
    pub fn normalize(mut self) -> Self {
        let total = self.total();
        self.0.iter_mut().for_each(|Scored(_, score)| *score /= total);
        self
    }
}

impl<E, K> std::ops::Deref for Over<E, K>
where
    E: CfrEdge,
    K: Meaning,
{
    type Target = [Scored<E>];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<E, K> IntoIterator for Over<E, K>
where
    E: CfrEdge,
    K: Meaning,
{
    type Item = Scored<E>;
    type IntoIter = smallvec::IntoIter<[Scored<E>; 8]>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<'vector, E, K> IntoIterator for &'vector Over<E, K>
where
    E: CfrEdge,
    K: Meaning,
{
    type Item = &'vector Scored<E>;
    type IntoIter = std::slice::Iter<'vector, Scored<E>>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl<E, K> FromIterator<Scored<E>> for Over<E, K>
where
    E: CfrEdge,
    K: Meaning,
{
    fn from_iter<I>(iter: I) -> Self
    where
        I: IntoIterator<Item = Scored<E>>,
    {
        Self(iter.into_iter().collect(), std::marker::PhantomData)
    }
}

impl<E, K> monge::Density for Over<E, K>
where
    E: CfrEdge,
    K: Meaning,
{
    type Support = E;

    fn density(&self, x: &E) -> Probability {
        self.iter()
            .find(|Scored(edge, _)| edge == x)
            .map_or(0.0, |Scored(_, score)| *score)
    }

    fn support(&self) -> impl Iterator<Item = E> {
        self.iter().map(|Scored(edge, _)| *edge)
    }
}
