use crate::*;
use mccfr::*;

/// A game that can deal one player a new hand and leave everything public as it is. This is all
/// a game owes a world: [`Stratum::restrict`] chooses the secret, and what to do if none fits.
pub trait Redeal: Encoding {
    /// Secrets to try before settling for any hand. Raise it where a miss is cheap.
    const REDRAWS: usize = 1;

    /// `game` with the [`Deal`] made, or `None` if no hand for it turned up.
    fn redeal<R>(&self, game: &GameOf<Self>, deal: DealOf<Self>, rng: &mut R) -> Option<GameOf<Self>>
    where
        R: rand::Rng + ?Sized;
}

/// A tabular solver deals the way its encoder does.
impl<N, R, W, S, const B: usize> Redeal for Tabular<N, R, W, S, B>
where
    N: Redeal,
    R: RegretSchedule,
    W: WeightSchedule,
    S: SamplingScheme,
{
    const REDRAWS: usize = N::REDRAWS;

    fn redeal<G>(&self, game: &GameOf<Self>, deal: DealOf<Self>, rng: &mut G) -> Option<GameOf<Self>>
    where
        G: rand::Rng + ?Sized,
    {
        self.encoder().redeal(game, deal, rng)
    }
}
