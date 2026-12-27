use crate::*;
use mccfr::units::Utility;
use mccfr::*;

/// A blueprint and the encoder it was trained with: the source every stack starts from.
pub struct Trained<'blueprint, N, P> {
    encoder: &'blueprint N,
    profile: &'blueprint P,
}

impl<N, P> Copy for Trained<'_, N, P> {}
impl<N, P> Clone for Trained<'_, N, P> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<'blueprint, S> From<&'blueprint S> for Trained<'blueprint, S::N, S::P>
where
    S: Grower,
{
    fn from(solver: &'blueprint S) -> Self {
        Self::new(solver.encoder(), solver.profile())
    }
}

impl<'blueprint, N, P> Trained<'blueprint, N, P> {
    pub fn new(encoder: &'blueprint N, profile: &'blueprint P) -> Self {
        Self { encoder, profile }
    }

    pub fn encoder(&self) -> &'blueprint N {
        self.encoder
    }

    pub fn profile(&self) -> &'blueprint P {
        self.profile
    }
}

impl<N, P> CfrSpec for Trained<'_, N, P>
where
    N: Encoding,
{
    type F = N::F;
}

impl<N, P> Encoding for Trained<'_, N, P>
where
    N: Encoding,
{
    fn public<I>(&self, game: &GameOf<Self>, past: I) -> PublicOf<Self>
    where
        I: IntoIterator<Item = EdgeOf<Self>>,
    {
        self.encoder().public(game, past)
    }

    fn secret(&self, game: &GameOf<Self>, turn: TurnOf<Self>) -> SecretOf<Self> {
        self.encoder().secret(game, turn)
    }
}

impl<'blueprint, N, P> Source for Trained<'blueprint, N, P>
where
    N: Frontier + Sync,
    P: Clock<F = N::F> + Sync,
{
    type Blueprint = Frozen<'blueprint, P>;

    const PICKS: usize = N::PICKS;

    fn blueprint(&self) -> Self::Blueprint {
        Frozen::from(self.profile())
    }

    fn payoff<R>(&self, at: &Horizon<GameOf<Self>>, picks: &Picks<TurnOf<Self>>, rng: &mut R) -> Utility
    where
        R: rand::Rng + ?Sized,
    {
        self.encoder().payoff(self.profile(), at, picks, rng)
    }
}

impl<N, P> Redeal for Trained<'_, N, P>
where
    N: Redeal,
{
    const REDRAWS: usize = N::REDRAWS;

    fn redeal<R>(&self, game: &GameOf<Self>, deal: DealOf<Self>, rng: &mut R) -> Option<GameOf<Self>>
    where
        R: rand::Rng + ?Sized,
    {
        self.encoder().redeal(game, deal, rng)
    }
}

impl<N, P> Sighted for Trained<'_, N, P>
where
    N: Sighted,
{
    type Hand = N::Hand;
    type Fine = N::Fine;

    fn hands(&self, game: &GameOf<Self>) -> impl Iterator<Item = Self::Hand> {
        self.encoder().hands(game)
    }

    fn sight(&self, game: &GameOf<Self>, hand: Self::Hand) -> Sight<Self::Fine, SecretOf<Self>> {
        self.encoder().sight(game, hand)
    }

    fn held(&self, game: &GameOf<Self>, turn: TurnOf<Self>) -> Self::Hand {
        self.encoder().held(game, turn)
    }

    fn deal(&self, game: &GameOf<Self>, turn: TurnOf<Self>, hand: Self::Hand) -> Option<GameOf<Self>> {
        self.encoder().deal(game, turn, hand)
    }
}
