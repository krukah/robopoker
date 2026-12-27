//! Bayesian belief over a player's private information given observed actions, whether told
//! apart by hand ([`Suppose::range`]) or by secret ([`Suppose::posterior`]).
//!
//! The likelihood P(actions | private) is the product of blueprint action probabilities along
//! the observed history.
use crate::units::Probability;
use crate::*;
use monge::Density;
use std::collections::BTreeMap;

/// Unnormalized distribution mapping each private value to its reach
/// probability, the product of blueprint action probabilities along the history.
#[derive(Debug, Clone)]
pub struct Posterior<P>(BTreeMap<P, Probability>)
where
    P: Copy + Ord;

impl<P> Default for Posterior<P>
where
    P: Copy + Ord,
{
    fn default() -> Self {
        Self(BTreeMap::default())
    }
}

impl<P> Posterior<P>
where
    P: Copy + Ord,
{
    /// Adds probability mass, returning self for chaining.
    #[must_use]
    pub fn add(mut self, private: P, prob: Probability) -> Self {
        *self.0.entry(private).or_insert(0.0) += prob;
        self
    }

    /// Mutable accumulate for fold patterns.
    pub fn accumulate(&mut self, private: P, prob: Probability) {
        *self.0.entry(private).or_insert(0.0) += prob;
    }

    /// What `private` carries, which is nothing if it is not there.
    pub fn mass(&self, private: &P) -> Probability {
        self.0.get(private).copied().unwrap_or(0.0)
    }

    /// Total probability mass in the distribution.
    pub fn total(&self) -> Probability {
        self.0.values().sum()
    }

    pub fn iter(&self) -> impl Iterator<Item = Scored<P>> + Clone + '_ {
        self.0.iter().map(|(private, prob)| Scored(*private, *prob))
    }

    /// Normalizes to sum to 1.
    #[must_use]
    pub fn normalize(mut self) -> Self {
        match self.total() {
            0f32 => self,
            mass => {
                self.0.values_mut().for_each(|p| *p /= mass);
                self
            }
        }
    }

    /// Projects to coarser granularity via a mapping function.
    pub fn project<Q, F>(self, f: F) -> Posterior<Q>
    where
        Q: Copy + Ord,
        F: Fn(P) -> Q,
    {
        self.into_iter()
            .fold(Posterior::default(), |post, Scored(p, prob)| post.add(f(p), prob))
    }
}

impl<P> Density for Posterior<P>
where
    P: CfrSecret,
{
    type Support = P;

    fn density(&self, x: &P) -> Probability {
        self.mass(x)
    }

    fn support(&self) -> impl Iterator<Item = P> {
        self.0.keys().copied()
    }
}

impl<P> IntoIterator for Posterior<P>
where
    P: Copy + Ord,
{
    type Item = Scored<P>;
    type IntoIter =
        std::iter::Map<std::collections::btree_map::IntoIter<P, Probability>, fn((P, Probability)) -> Scored<P>>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter().map(|(p, prob)| Scored(p, prob))
    }
}

impl<P> FromIterator<Scored<P>> for Posterior<P>
where
    P: Copy + Ord,
{
    fn from_iter<I>(iter: I) -> Self
    where
        I: IntoIterator<Item = Scored<P>>,
    {
        iter.into_iter()
            .fold(Self::default(), |post, Scored(p, prob)| post.add(p, prob))
    }
}
