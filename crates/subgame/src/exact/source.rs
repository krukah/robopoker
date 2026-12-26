use crate::*;
use mccfr::units::Utility;
use mccfr::*;

/// A source solved over concrete hands told apart at grain `G`, for as long as the public cards
/// stand still. Every hand is sighted once up front, so dealing and encoding are table lookups.
pub struct Exact<'blueprint, N, G, const D: usize>
where
    N: DepthSampler<D> + Sighted,
    G: Grain,
{
    inner: &'blueprint N,
    blueprint: ExactProfile<'blueprint, N::Blueprint, KeyOf<N, G>>,
    sights: Sights<N::Hand, SightOf<N, G>>,
    ranges: FxHashMap<TurnOf<N>, HoldingsOf<N, G>>,
}

impl<'blueprint, N, G, const D: usize> Exact<'blueprint, N, G, D>
where
    N: DepthSampler<D> + Sighted,
    G: Grain,
{
    /// Sights every hand possible at `game`, whose public cards must be the whole solve's, and
    /// deals each player from its range.
    pub fn new<R>(inner: &'blueprint N, game: &GameOf<N>, ranges: R) -> Self
    where
        R: IntoIterator<Item = Range<TurnOf<N>, N::Hand>>,
    {
        let sights = Sights::new(inner.hands(game), |hand| inner.sight(game, hand).at::<G>());
        Self {
            inner,
            blueprint: View::new(inner.blueprint()),
            ranges: ranges
                .into_iter()
                .map(|Range(turn, range)| (turn, sights.file(range)))
                .collect(),
            sights,
        }
    }

    pub fn inner(&self) -> &'blueprint N {
        self.inner
    }

    /// `turn`, with its range over the solve's secrets.
    pub fn holder<const W: usize>(&self, turn: TurnOf<N>) -> HolderOf<Self, W> {
        Holder::new(turn, self.ranges()[&turn].posterior().partition())
    }

    /// The solve's own info set for `hand` at `info`.
    pub fn lift(&self, info: InfoOf<N>, hand: N::Hand) -> InfoOf<Self> {
        Composite::new(info.public(), self.sights().of(hand))
    }

    fn sights(&self) -> &Sights<N::Hand, SightOf<N, G>> {
        &self.sights
    }

    fn ranges(&self) -> &FxHashMap<TurnOf<N>, HoldingsOf<N, G>> {
        &self.ranges
    }
}

impl<N, G, const D: usize> CfrSpec for Exact<'_, N, G, D>
where
    N: DepthSampler<D> + Sighted,
    G: Grain,
{
    type F = ExactInfo<InfoOf<N>, KeyOf<N, G>>;
}

impl<N, G, const D: usize> Encoding for Exact<'_, N, G, D>
where
    N: DepthSampler<D> + Sighted,
    G: Grain,
{
    fn public<P>(&self, game: &GameOf<Self>, past: P) -> PublicOf<Self>
    where
        P: IntoIterator<Item = EdgeOf<Self>>,
    {
        self.inner().public(game, past)
    }

    fn secret(&self, game: &GameOf<Self>) -> SecretOf<Self> {
        self.holding(game, game.turn())
    }
}

impl<'blueprint, N, G, const D: usize> DepthSampler<D> for Exact<'blueprint, N, G, D>
where
    N: DepthSampler<D> + Sighted,
    G: Grain,
{
    type Blueprint = ExactProfile<'blueprint, N::Blueprint, KeyOf<N, G>>;

    fn blueprint(&self) -> &Self::Blueprint {
        &self.blueprint
    }

    fn holding(&self, game: &GameOf<Self>, turn: TurnOf<Self>) -> SecretOf<Self> {
        self.sights().of(self.inner().held(game, turn))
    }

    fn payoff<R>(&self, at: &Horizon<GameOf<Self>>, picks: Picks, rng: &mut R) -> Utility
    where
        R: rand::Rng + ?Sized,
    {
        self.inner().payoff(at, picks, rng)
    }
}

impl<N, G, const D: usize> Redeal for Exact<'_, N, G, D>
where
    N: DepthSampler<D> + Sighted,
    G: Grain,
{
    const REDRAWS: usize = 1 << 6;

    /// One hand drawn by reach, which misses if the other player holds one of its cards.
    fn redeal<R>(&self, game: &GameOf<Self>, deal: DealOf<Self>, rng: &mut R) -> Option<GameOf<Self>>
    where
        R: rand::Rng + ?Sized,
    {
        let hold = |hand| self.inner().deal(game, deal.turn(), hand);
        match deal.secret() {
            Some(ref sight) => self.ranges()[&deal.turn()].draw(sight, rng).and_then(hold),
            None => std::iter::repeat_with(|| self.sights().any(rng))
                .flatten()
                .find_map(hold),
        }
    }
}
