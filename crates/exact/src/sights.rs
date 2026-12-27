use crate::*;
use mccfr::*;
use rand::seq::IteratorRandom;
use subgame::Label;

/// The secret a solve gives each hand the public cards leave possible.
pub struct Sights<H, Y>(FxHashMap<H, Y>);

impl<H, Y> Sights<H, Y>
where
    H: Copy + Eq + std::hash::Hash,
    Y: Label,
{
    /// Looks each hand up with `sight`.
    pub fn new<I, F>(hands: I, sight: F) -> Self
    where
        I: IntoIterator<Item = H>,
        F: Fn(H) -> Y,
    {
        Self(hands.into_iter().map(|hand| (hand, sight(hand))).collect())
    }

    pub fn of(&self, hand: H) -> Y {
        self.0[&hand]
    }

    pub fn iter(&self) -> impl Iterator<Item = (H, Y)> {
        self.0.iter().map(|(hand, secret)| (*hand, *secret))
    }

    /// Any hand at all, whatever its reach.
    pub fn any<R>(&self, rng: &mut R) -> Option<H>
    where
        R: rand::Rng + ?Sized,
    {
        self.0.keys().choose(rng).copied()
    }

    /// Files a range's hands under their secrets.
    pub fn file<I>(&self, range: I) -> Holdings<H, Y>
    where
        I: IntoIterator<Item = Scored<H>>,
    {
        range
            .into_iter()
            .fold(Holdings::default(), |held, hand| held.file(self.of(hand.0), hand))
    }
}
