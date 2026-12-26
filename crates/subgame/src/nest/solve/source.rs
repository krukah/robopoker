use crate::*;
use mccfr::units::Utility;
use mccfr::*;

/// A source whose menu gains one off-tree action at the entry, solved over the source's own
/// blueprint.
pub struct Nest<'blueprint, N, const D: usize>
where
    N: DepthSampler<D>,
    GameOf<N>: Augmentable,
{
    inner: &'blueprint N,
    blueprint: NestProfile<'blueprint, N::Blueprint>,
    off: OffOf<N>,
}

impl<'blueprint, N, const D: usize> Nest<'blueprint, N, D>
where
    N: DepthSampler<D>,
    GameOf<N>: Augmentable,
{
    pub fn new(inner: &'blueprint N, off: OffOf<N>) -> Self {
        Self {
            inner,
            blueprint: View::new(inner.blueprint()),
            off,
        }
    }

    /// The decision the off-tree action is taken from.
    pub fn entry(&self, game: GameOf<N>) -> GameOf<Self> {
        NestGame::entry(game, self.off())
    }

    /// The same way in, to a game whose menu has the off-tree action.
    pub fn recall(&self, recall: &CfrRecall<GameOf<N>>) -> CfrRecall<GameOf<Self>> {
        CfrRecall::new(
            recall
                .descents()
                .iter()
                .map(|Descent(turn, edge)| Descent(*turn, NestEdge::Game(*edge))),
            self.entry(recall.game()),
        )
    }

    fn inner(&self) -> &'blueprint N {
        self.inner
    }

    fn off(&self) -> OffOf<N> {
        self.off
    }
}

impl<N, const D: usize> CfrSpec for Nest<'_, N, D>
where
    N: DepthSampler<D>,
    GameOf<N>: Augmentable,
{
    type F = NestInfo<InfoOf<N>, OffOf<N>>;
}

impl<N, const D: usize> Encoding for Nest<'_, N, D>
where
    N: DepthSampler<D>,
    GameOf<N>: Augmentable,
{
    /// The inner public half from the path with its off-tree edge stood in for, then the tag.
    fn public<P>(&self, game: &GameOf<Self>, past: P) -> PublicOf<Self>
    where
        P: IntoIterator<Item = EdgeOf<Self>>,
    {
        NestPublic::tag(
            self.inner()
                .public(game.inner(), past.into_iter().map(NestEdge::canonical::<GameOf<N>>)),
            game,
        )
    }

    fn secret(&self, game: &GameOf<Self>) -> SecretOf<Self> {
        self.inner().secret(game.inner())
    }
}

impl<'blueprint, N, const D: usize> DepthSampler<D> for Nest<'blueprint, N, D>
where
    N: DepthSampler<D>,
    GameOf<N>: Augmentable,
{
    type Blueprint = NestProfile<'blueprint, N::Blueprint>;

    fn blueprint(&self) -> &Self::Blueprint {
        &self.blueprint
    }

    fn holding(&self, game: &GameOf<Self>, turn: TurnOf<Self>) -> SecretOf<Self> {
        self.inner().holding(game.inner(), turn)
    }

    /// Priced by the inner source, which reads the off-tree action as its stand-in.
    fn payoff<R>(&self, at: &Horizon<GameOf<Self>>, picks: Picks, rng: &mut R) -> Utility
    where
        R: rand::Rng + ?Sized,
    {
        let ref walk = at
            .prefix()
            .iter()
            .map(|Descent(turn, edge)| Descent(*turn, edge.canonical::<GameOf<N>>()))
            .collect::<Prefix<_>>();
        self.inner()
            .payoff(&Horizon::new(walk, *at.game().inner(), at.internal()), picks, rng)
    }
}

/// Hands are dealt at the entry alone, so every deal is one.
impl<N, const D: usize> Sighted for Nest<'_, N, D>
where
    N: DepthSampler<D> + Sighted,
    GameOf<N>: Augmentable,
{
    type Hand = N::Hand;
    type Fine = N::Fine;

    fn hands(&self, game: &GameOf<Self>) -> impl Iterator<Item = Self::Hand> {
        self.inner().hands(game.inner())
    }

    fn sight(&self, game: &GameOf<Self>, hand: Self::Hand) -> Sight<Self::Fine, SecretOf<Self>> {
        self.inner().sight(game.inner(), hand)
    }

    fn held(&self, game: &GameOf<Self>, turn: TurnOf<Self>) -> Self::Hand {
        self.inner().held(game.inner(), turn)
    }

    fn deal(&self, game: &GameOf<Self>, turn: TurnOf<Self>, hand: Self::Hand) -> Option<GameOf<Self>> {
        self.inner().deal(game.inner(), turn, hand).map(|game| self.entry(game))
    }
}

impl<N, const D: usize> Redeal for Nest<'_, N, D>
where
    N: DepthSampler<D> + Redeal,
    GameOf<N>: Augmentable,
{
    const REDRAWS: usize = N::REDRAWS;

    fn redeal<R>(&self, game: &GameOf<Self>, deal: DealOf<Self>, rng: &mut R) -> Option<GameOf<Self>>
    where
        R: rand::Rng + ?Sized,
    {
        self.inner()
            .redeal(game.inner(), deal, rng)
            .map(|game| self.entry(game))
    }
}
