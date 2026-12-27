use super::*;
use mccfr::units::Utility;
use mccfr::*;
use subgame::*;

#[derive(Default)]
pub struct RpsEncoder;

impl CfrSpec for RpsEncoder {
    type F = RpsTurn;
}

impl Encoding for RpsEncoder {
    fn public<P>(&self, game: &GameOf<Self>, _: P) -> PublicOf<Self>
    where
        P: IntoIterator<Item = EdgeOf<Self>>,
    {
        game.turn()
    }

    fn secret(&self, _: &GameOf<Self>, _: TurnOf<Self>) -> SecretOf<Self> {}
}

impl Frontier for RpsEncoder {
    const PICKS: usize = 1;

    fn payoff<P, R>(&self, _: &P, _: &Horizon<GameOf<Self>>, _: &Picks<TurnOf<Self>>, _: &mut R) -> Utility
    where
        P: Profile<F = Self::F>,
        R: rand::Rng + ?Sized,
    {
        unreachable!("no throw waits on chance")
    }
}

impl Redeal for RpsEncoder {
    fn redeal<R>(&self, game: &GameOf<Self>, _: DealOf<Self>, _: &mut R) -> Option<GameOf<Self>>
    where
        R: rand::Rng + ?Sized,
    {
        Some(*game)
    }
}
