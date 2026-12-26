use super::*;
use pokerkit::*;

/// What an info set keeps of the betting: the current street's edges, and as much of the earlier
/// streets as its lookback reads. Each implementor is one `--lookback`; [`Myopic`] keeps the
/// street alone and is the historical key.
pub trait Hindsight
where
    Self: Copy + Default + Eq + Ord + std::hash::Hash,
    Self: std::fmt::Debug + std::fmt::Display,
    Self: Send + Sync + 'static,
{
    /// Packed words in the `past` column.
    const WORDS: usize;

    /// The memory at a decision whose street opened with `banked` chips in the pot, given the
    /// path's edges nearest first.
    fn recall<I>(banked: Chips, past: I) -> Self
    where
        I: Iterator<Item = Edge>;

    /// The current street's edges.
    fn subgame(&self) -> Subgame;

    /// Exactly [`Self::WORDS`] packed words, the street's first.
    fn words(&self) -> impl Iterator<Item = u64>;

    /// Inverse of [`Self::words`].
    fn unpack<I>(words: I) -> Self
    where
        I: Iterator<Item = u64>;
}
