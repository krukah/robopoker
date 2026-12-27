use crate::*;
use mccfr::units::Utility;
use mccfr::*;

/// What a solve is built over: the encoding it keys by, the blueprint it starts from, and what the
/// rest of the hand is worth where it stops. A wrapper owns the source it wraps.
pub trait Source: Encoding + Send + Sync {
    type Blueprint: Clock<F = Self::F> + Copy + Send + Sync;

    /// Continuations it can tell apart at the horizon. A solve may offer fewer, never more.
    const PICKS: usize;
    /// Deals across which its encoding holds good. A solve may stop sooner, never later.
    const REACH: usize = usize::MAX;

    fn blueprint(&self) -> Self::Blueprint;

    /// What the walker wins when every player follows its pick from `at` on.
    fn payoff<R>(&self, at: &Horizon<GameOf<Self>>, picks: &Picks<TurnOf<Self>>, rng: &mut R) -> Utility
    where
        R: rand::Rng + ?Sized;
}
