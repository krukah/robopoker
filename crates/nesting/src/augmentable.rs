use crate::*;
use mccfr::*;

/// A game that can play an **off-abstraction** action, one its training grid leaves out (an
/// off-tree bet size, for poker). This trait is all that nesting asks of a game.
pub trait Augmentable: CfrGame {
    /// The action's own payload (a sized bet, for poker).
    type Off: OffPayload;

    /// The state after the off-tree action, which must be legal here. Judging that, and any limit
    /// the domain sets on it, is the caller's job.
    #[must_use]
    fn augment(&self, off: Self::Off) -> Self;

    /// The canonical edge nearest `off`, which every blueprint lookup past it reads instead.
    fn standin(off: Self::Off) -> Self::E;

    /// Whether `off` is so near its stand-in that it takes its place on the menu, rather than one
    /// beside it.
    fn near(off: Self::Off) -> bool;
}

/// The off-abstraction payload of the game a spec names.
pub type OffOf<X> = <GameOf<X> as Augmentable>::Off;
