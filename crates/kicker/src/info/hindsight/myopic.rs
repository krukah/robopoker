use super::*;
use pokerkit::*;

/// The current street's edges and nothing before them: the historical key, byte for byte.
#[derive(Debug, Default, Clone, Copy, Eq, Hash, PartialEq, Ord, PartialOrd)]
pub struct Myopic(pub(super) Subgame);

impl From<Subgame> for Myopic {
    fn from(subgame: Subgame) -> Self {
        Self(subgame)
    }
}

impl Hindsight for Myopic {
    const WORDS: usize = WORDS;

    /// Drains the street through its `Draw`, keeping its nearest [`Subgame::CAPACITY`] edges,
    /// since a live min-raise war can outrun the grid's raise cap.
    fn recall<I>(_: Chips, past: I) -> Self
    where
        I: Iterator<Item = Edge>,
    {
        Self(
            past.take_while(Edge::is_choice)
                .enumerate()
                .filter_map(|(i, edge)| (i < Subgame::CAPACITY).then_some(edge))
                .collect::<Subgame>()
                .rev()
                .collect(),
        )
    }

    fn subgame(&self) -> Subgame {
        self.0
    }

    fn words(&self) -> impl Iterator<Item = u64> {
        self.0.words().into_iter()
    }

    fn unpack<I>(words: I) -> Self
    where
        I: Iterator<Item = u64>,
    {
        let mut words = words.take(WORDS);
        Self(Subgame::from(std::array::from_fn(|_| words.next().unwrap_or(0))))
    }
}

impl std::fmt::Display for Myopic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
