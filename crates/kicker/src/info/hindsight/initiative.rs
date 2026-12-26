use super::*;
use pokerkit::*;

/// A [`Gist`] of the street before this one alone: the pot, and who raised last.
#[derive(Debug, Default, Clone, Copy, Eq, Hash, PartialEq, Ord, PartialOrd)]
pub struct Initiative(pub(super) Gist);

impl Hindsight for Initiative {
    const WORDS: usize = Gist::WORDS;

    fn recall<I>(banked: Chips, mut past: I) -> Self
    where
        I: Iterator<Item = Edge>,
    {
        Self(Gist::summarize(Myopic::recall(banked, past.by_ref()), banked, past.take_while(Edge::is_choice)))
    }

    fn subgame(&self) -> Subgame {
        self.0.subgame()
    }

    fn words(&self) -> impl Iterator<Item = u64> {
        self.0.words()
    }

    fn unpack<I>(words: I) -> Self
    where
        I: Iterator<Item = u64>,
    {
        Self(Gist::unpack(words))
    }
}

impl std::fmt::Display for Initiative {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
