use crate::*;
use mccfr::*;

/// One world of a [`Holder`]'s range, which its next hand is dealt from.
pub struct Stratum<'range, T, Y, const W: usize>
where
    T: CfrTurn,
    Y: CfrSecret,
{
    holder: &'range Holder<T, Y, W>,
    world: World,
}

/// A [`Stratum`] in the game a spec names.
pub type StratumOf<'range, N, const W: usize> = Stratum<'range, TurnOf<N>, SecretOf<N>, W>;

impl<'range, T, Y, const W: usize> Stratum<'range, T, Y, W>
where
    T: CfrTurn,
    Y: CfrSecret,
{
    pub fn new(holder: &'range Holder<T, Y, W>, world: World) -> Self {
        Self { holder, world }
    }

    fn holder(&self) -> &'range Holder<T, Y, W> {
        self.holder
    }

    pub fn turn(&self) -> T {
        self.holder().turn()
    }

    pub fn world(&self) -> World {
        self.world
    }

    /// See [`Belief::draw`].
    pub fn draw<R>(&self, rng: &mut R) -> Option<Y>
    where
        R: rand::Rng + ?Sized,
    {
        self.holder().belief().draw(self.world(), rng)
    }

    /// `game` with this player dealt a hand from this world, secrets drawn by reach. Any hand
    /// will do once [`Redeal::REDRAWS`] of them miss, or if the world holds no mass.
    pub fn restrict<N, R>(&self, source: &N, game: &GameOf<N>, rng: &mut R) -> GameOf<N>
    where
        N: Redeal<F: CfrInfo<Y = Y, X: CfrPublic<G: CfrGame<T = T>>>>,
        R: rand::Rng + ?Sized,
    {
        (0..N::REDRAWS)
            .map_while(|_| {
                self.draw(rng)
                    .map(|secret| source.redeal(game, Deal::new(self.turn(), secret), rng))
            })
            .flatten()
            .next()
            .or_else(|| source.redeal(game, Deal::any(self.turn()), rng))
            .expect("the public cards leave a hand to deal")
    }
}
