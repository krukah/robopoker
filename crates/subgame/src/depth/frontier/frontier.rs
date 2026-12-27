use crate::*;
use mccfr::units::Utility;
use mccfr::*;

/// An encoder that can price the rest of a hand against a blueprint.
pub trait Frontier: Encoding {
    /// Continuations it tells apart. The first is the blueprint as it stands.
    const PICKS: usize;

    /// What the walker wins when every player follows its pick from `at` on.
    fn payoff<P, R>(
        &self,
        blueprint: &P,
        at: &Horizon<GameOf<Self>>,
        picks: &Picks<TurnOf<Self>>,
        rng: &mut R,
    ) -> Utility
    where
        P: Profile<F = Self::F>,
        R: rand::Rng + ?Sized;
}
