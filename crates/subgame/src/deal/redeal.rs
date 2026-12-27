use crate::*;
use mccfr::*;

/// What a player holds as the others see it, in the game a spec names.
pub type RangeOf<N> = Range<TurnOf<N>, SecretOf<N>>;

/// A game that can deal one player a new hand and leave everything public as it is.
pub trait Redeal: Encoding {
    /// Secrets to try before settling for any hand. Raise it where a miss is cheap.
    const REDRAWS: usize = 1;

    /// `game` with the [`Deal`] made, or `None` if no hand for it turned up.
    fn redeal<R>(&self, game: &GameOf<Self>, deal: DealOf<Self>, rng: &mut R) -> Option<GameOf<Self>>
    where
        R: rand::Rng + ?Sized;

    /// `game` with a player dealt a hand from its range, secrets drawn by reach. Any hand will do
    /// once [`Self::REDRAWS`] of them miss, or if the range holds no mass.
    fn restrict<R>(&self, game: &GameOf<Self>, Range(turn, held): &RangeOf<Self>, rng: &mut R) -> GameOf<Self>
    where
        R: rand::Rng + ?Sized,
    {
        (0..Self::REDRAWS)
            .map_while(|_| {
                held.iter()
                    .draw(rng)
                    .map(|secret| self.redeal(game, Deal::new(*turn, secret), rng))
            })
            .flatten()
            .next()
            .or_else(|| self.redeal(game, Deal::any(*turn), rng))
            .expect("the public cards leave a hand to deal")
    }
}
