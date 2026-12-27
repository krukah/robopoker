use crate::units::Probability;
use crate::*;
use std::collections::BTreeMap;

/// What a player did at the decisions it took from something other than the blueprint: how likely
/// each hand was to do the same, by how many decisions of the line came before it.
#[derive(Debug, Clone)]
pub struct Diary<H>(BTreeMap<usize, Posterior<H>>)
where
    H: Copy + Ord;

impl<H> Default for Diary<H>
where
    H: Copy + Ord,
{
    fn default() -> Self {
        Self(BTreeMap::default())
    }
}

impl<H> FromIterator<(usize, Posterior<H>)> for Diary<H>
where
    H: Copy + Ord,
{
    fn from_iter<I>(iter: I) -> Self
    where
        I: IntoIterator<Item = (usize, Posterior<H>)>,
    {
        Self(iter.into_iter().collect())
    }
}

impl<H> Diary<H>
where
    H: Copy + Ord,
{
    /// [`Suppose::ranges`], by what is written here where a decision is, and else by `blueprint`.
    pub fn ranges<N, P>(&self, encoder: &N, blueprint: &P, line: &N::Line) -> impl Iterator<Item = Range<TurnOf<N>, H>>
    where
        N: Suppose<Hand = H>,
        P: Profile<F = N::F>,
    {
        (0..<TurnOf<N>>::players()).map(<TurnOf<N>>::from).map(|turn| {
            Range(
                turn,
                encoder
                    .candidates(line, turn)
                    .map(|hand| Scored(hand, self.amend(encoder.odds(blueprint, line, turn, hand), &hand)))
                    .collect(),
            )
        })
    }

    /// The product of a blueprint's `odds`, but for the decisions written here.
    fn amend<I>(&self, odds: I, hand: &H) -> Probability
    where
        I: IntoIterator<Item = (usize, Probability)>,
    {
        odds.into_iter()
            .map(|(decisions, odds)| self.reach(decisions, hand).unwrap_or(odds))
            .product()
    }

    /// How likely `hand` was to do what was done after so many `decisions`, or `None` if that was
    /// left to the blueprint.
    pub fn reach(&self, decisions: usize, hand: &H) -> Option<Probability> {
        self.0.get(&decisions).map(|hands| hands.mass(hand))
    }
}
