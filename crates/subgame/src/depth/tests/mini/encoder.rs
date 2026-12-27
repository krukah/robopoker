use super::*;
use crate::*;
use mccfr::units::Utility;
use mccfr::*;

pub struct MiniEncoder<const P: usize>;

impl<const P: usize> CfrSpec for MiniEncoder<P> {
    type F = MiniInfo<P>;
}

impl<const P: usize> Encoding for MiniEncoder<P> {
    fn public<I>(&self, game: &GameOf<Self>, _: I) -> PublicOf<Self>
    where
        I: IntoIterator<Item = EdgeOf<Self>>,
    {
        MiniInfo::from(*game)
    }

    fn secret(&self, _: &GameOf<Self>, _: TurnOf<Self>) -> SecretOf<Self> {}
}

/// A pick is worth its own index to whoever makes it, whatever the others do: far from zero-sum.
impl<const P: usize> Frontier for MiniEncoder<P> {
    const PICKS: usize = 4;

    fn payoff<B, R>(&self, _: &B, at: &Horizon<GameOf<Self>>, picks: &Picks<TurnOf<Self>>, _: &mut R) -> Utility
    where
        B: Profile<F = Self::F>,
        R: rand::Rng + ?Sized,
    {
        picks.of(at.walker()).index() as Utility
    }
}

impl<const P: usize> Redeal for MiniEncoder<P> {
    fn redeal<R>(&self, game: &GameOf<Self>, _: DealOf<Self>, _: &mut R) -> Option<GameOf<Self>>
    where
        R: rand::Rng + ?Sized,
    {
        Some(*game)
    }
}

impl<const P: usize> MiniEncoder<P> {
    /// A solve from the first decision, for whoever acts after `played`.
    pub fn solver<I>(played: I) -> SubgameSolver<Trained<'static, Self, MiniBlueprint<P>>, 4>
    where
        I: IntoIterator<Item = MiniEdge> + Clone,
    {
        SubgameSolver::new(
            Trained::new(&Self, &MiniBlueprint),
            Entry::new([], Line::new(MiniTurn::Seat(played.clone().into_iter().count()), MiniGame::default(), played)),
            (0..P).map(|seat| Range(MiniTurn::Seat(seat), Posterior::default().add((), 1.0))),
            Seed::from(0),
        )
    }
}
