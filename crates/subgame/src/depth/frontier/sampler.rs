//! Trait for sampling biased continuation payoffs at frontier nodes.
use crate::*;
use mccfr::units::Utility;
use mccfr::*;

/// Samples frontier payoffs. The implementor bundles a [`Encoding`] with a blueprint
/// profile, so `&self` serves both game encoding and strategy lookup.
///
/// `payoff` is the only place the meaning of a `Continuation(k)` index is pinned down — that
/// contract is game-specific and lives nowhere else.
pub trait DepthSampler<const D: usize>: Encoding {
    type Blueprint: Profile<F = Self::F>;

    fn blueprint(&self) -> &Self::Blueprint;
    /// The internal player's payoff when both players follow their `picks` from `at` on.
    fn payoff<R>(&self, at: &Horizon<GameOf<Self>>, picks: Picks, rng: &mut R) -> Utility
    where
        R: rand::Rng + ?Sized;
    /// The secret `turn` holds, whoever is to act.
    fn holding(&self, game: &GameOf<Self>, turn: TurnOf<Self>) -> SecretOf<Self>;
}

/// A tabular solver samples frontiers with its encoder against its own profile.
impl<N, R, W, S, const B: usize, const D: usize> DepthSampler<D> for Tabular<N, R, W, S, B>
where
    N: Frontier<D>,
    R: RegretSchedule,
    W: WeightSchedule,
    S: SamplingScheme,
{
    type Blueprint = Book<N::F>;

    fn blueprint(&self) -> &Book<N::F> {
        self.profile()
    }

    fn payoff<G>(&self, at: &Horizon<GameOf<Self>>, picks: Picks, rng: &mut G) -> Utility
    where
        G: rand::Rng + ?Sized,
    {
        self.encoder().payoff(self.profile(), at, picks, rng)
    }

    fn holding(&self, game: &GameOf<Self>, turn: TurnOf<Self>) -> SecretOf<Self> {
        self.encoder().holding(game, turn)
    }
}
