use crate::*;

/// A game that can be played from the start, and so trained. A wrapper that only ever begins
/// where a live hand stands is not one.
pub trait Rooted: CfrGame {
    /// A fresh deal.
    fn root() -> Self;

    /// Root node for exploitability computation.
    ///
    /// Override for games needing a different starting state — e.g. a chance
    /// node that deals all possible hands.
    fn exploitability_root() -> Self {
        Self::root()
    }
}
