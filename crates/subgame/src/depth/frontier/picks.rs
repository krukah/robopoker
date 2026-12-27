use crate::*;
use mccfr::*;

/// The continuation each player follows past a horizon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picks<T>(smallvec::SmallVec<[(T, Continuation); 4]>)
where
    T: CfrTurn;

impl<T> Picks<T>
where
    T: CfrTurn,
{
    /// What `turn` follows.
    pub fn of(&self, turn: T) -> Continuation {
        self.0
            .iter()
            .find(|(other, _)| *other == turn)
            .map(|(_, pick)| *pick)
            .expect("every player has picked")
    }

    /// These, and `turn`'s.
    #[must_use]
    pub fn with(&self, turn: T, pick: Continuation) -> Self {
        self.0.iter().copied().chain(std::iter::once((turn, pick))).collect()
    }
}

impl<T> FromIterator<(T, Continuation)> for Picks<T>
where
    T: CfrTurn,
{
    fn from_iter<I>(picks: I) -> Self
    where
        I: IntoIterator<Item = (T, Continuation)>,
    {
        Self(picks.into_iter().collect())
    }
}
