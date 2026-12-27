use crate::*;
use mccfr::units::Utility;
use mccfr::*;
use subgame::*;

/// A source solved over concrete hands told apart at grain `G`, for as long as the public cards
/// stand still. Every hand is sighted once up front, so dealing and encoding are table lookups.
pub struct Exact<N, G>
where
    N: Source + Sighted,
    G: Grain,
{
    inner: N,
    sights: Sights<N::Hand, SightOf<N, G>>,
    holdings: FxHashMap<TurnOf<N>, HoldingsOf<N, G>>,
}

impl<N, G> Exact<N, G>
where
    N: Source + Sighted,
    G: Grain,
{
    /// Sights every hand possible at `game`, whose public cards must be the whole solve's, and
    /// deals each player from its range.
    pub fn new<R>(inner: N, game: &GameOf<N>, ranges: R) -> Self
    where
        R: IntoIterator<Item = Range<TurnOf<N>, N::Hand>>,
    {
        let sights = Sights::new(inner.hands(game), |hand| G::blur(inner.sight(game, hand)));
        Self {
            holdings: ranges
                .into_iter()
                .map(|Range(turn, range)| (turn, sights.file(range)))
                .collect(),
            sights,
            inner,
        }
    }

    /// What every player holds, over the solve's secrets.
    pub fn ranges(&self) -> impl Iterator<Item = RangeOf<Self>> {
        self.holdings()
            .iter()
            .map(|(turn, held)| Range(*turn, held.posterior()))
    }

    /// The solve of these hands from `entry`, which must start on the public cards they were sighted
    /// on.
    pub fn enter<const D: usize>(self, entry: Entry<GameOf<N>>, seed: Seed) -> SubgameSolver<Self, D> {
        let ranges = self.ranges().collect::<Vec<_>>();
        SubgameSolver::new(self, entry, ranges, seed)
    }

    /// Every hand the public cards leave possible, and the secret the solve gives it.
    pub fn hands(&self) -> impl Iterator<Item = (N::Hand, SecretOf<Self>)> {
        self.sights().iter()
    }

    /// The secret the solve gives `hand`.
    pub fn sight(&self, hand: N::Hand) -> SecretOf<Self> {
        self.sights().of(hand)
    }

    fn inner(&self) -> &N {
        &self.inner
    }

    fn sights(&self) -> &Sights<N::Hand, SightOf<N, G>> {
        &self.sights
    }

    fn holdings(&self) -> &FxHashMap<TurnOf<N>, HoldingsOf<N, G>> {
        &self.holdings
    }
}

impl<N, G> CfrSpec for Exact<N, G>
where
    N: Source + Sighted,
    G: Grain,
{
    type F = ExactInfo<InfoOf<N>, KeyOf<N, G>>;
}

impl<N, G> Encoding for Exact<N, G>
where
    N: Source + Sighted,
    G: Grain,
{
    fn public<P>(&self, game: &GameOf<Self>, past: P) -> PublicOf<Self>
    where
        P: IntoIterator<Item = EdgeOf<Self>>,
    {
        self.inner().public(game, past)
    }

    fn secret(&self, game: &GameOf<Self>, turn: TurnOf<Self>) -> SecretOf<Self> {
        self.sight(self.inner().held(game, turn))
    }
}

impl<N, G> Source for Exact<N, G>
where
    N: Source + Sighted,
    G: Grain,
{
    type Blueprint = View<N::Blueprint, ExactLens<InfoOf<N>, KeyOf<N, G>>>;

    const PICKS: usize = N::PICKS;
    /// The sights are for one set of public cards.
    const REACH: usize = 0;

    fn blueprint(&self) -> Self::Blueprint {
        View::new(self.inner().blueprint())
    }

    fn payoff<R>(&self, at: &Horizon<GameOf<Self>>, picks: &Picks<TurnOf<Self>>, rng: &mut R) -> Utility
    where
        R: rand::Rng + ?Sized,
    {
        self.inner().payoff(at, picks, rng)
    }
}

impl<N, G> Redeal for Exact<N, G>
where
    N: Source + Sighted,
    G: Grain,
{
    const REDRAWS: usize = 1 << 6;

    /// One hand drawn by reach, which misses if another player holds one of its cards.
    fn redeal<R>(&self, game: &GameOf<Self>, deal: DealOf<Self>, rng: &mut R) -> Option<GameOf<Self>>
    where
        R: rand::Rng + ?Sized,
    {
        let hold = |hand| self.inner().deal(game, deal.turn(), hand);
        match deal.secret() {
            Some(ref sight) => self.holdings()[&deal.turn()].draw(sight, rng).and_then(hold),
            None => std::iter::repeat_with(|| self.sights().any(rng))
                .flatten()
                .find_map(hold),
        }
    }
}
