use crate::*;
use mccfr::*;

/// A source's encoding, stopped at a horizon. `prefix` is what was played before the solve began,
/// which every path in its trees continues, so blueprint lookups land where they were trained.
pub struct DepthEncoder<N, const D: usize>
where
    N: Source,
{
    inner: N,
    prefix: Prefix<GameOf<N>>,
    seed: Seed,
}

impl<N, const D: usize> DepthEncoder<N, D>
where
    N: Source,
{
    pub fn new(inner: N, prefix: Prefix<GameOf<N>>, seed: Seed) -> Self {
        Self { inner, prefix, seed }
    }

    pub fn inner(&self) -> &N {
        &self.inner
    }

    pub fn prefix(&self) -> &Prefix<GameOf<N>> {
        &self.prefix
    }

    fn seed(&self) -> Seed {
        self.seed
    }

    /// What each of the walker's replies is worth against the picks made on the way to `node`.
    fn price(&self, node: &Node<InfoOf<Self>>) -> Payoffs<D> {
        let ref mut rng = self.seed().rng((node.seed(), node.index()));
        let (game, walker) = (node.game(), node.game().walker());
        let ref picks = node
            .filter_map(|Ascent(edge, parent)| edge.pick().map(|pick| (parent.game().turn(), pick)))
            .collect::<Picks<_>>();
        let mut local = node
            .filter_map(|Ascent(edge, parent)| edge.game().map(|edge| Descent(parent.game().turn(), edge)))
            .collect::<smallvec::SmallVec<[_; 16]>>();
        local.reverse();
        let ref walk = self.prefix().into_iter().chain(local).collect::<Prefix<_>>();
        let ref at = Horizon::new(walk, Twin::from(*game.inner()), walker);
        Payoffs::tabulate(|reply| self.inner().payoff(at, &picks.with(walker, reply), rng))
    }
}

impl<N, const D: usize> CfrSpec for DepthEncoder<N, D>
where
    N: Source,
{
    type F = DepthInfo<InfoOf<N>, D>;
}

impl<N, const D: usize> Encoding for DepthEncoder<N, D>
where
    N: Source,
{
    /// A pick keys by who makes it, and not by what the others picked, which it cannot see.
    fn public<P>(&self, game: &GameOf<Self>, past: P) -> PublicOf<Self>
    where
        P: IntoIterator<Item = EdgeOf<Self>>,
    {
        let inner = self.inner().public(
            game.inner(),
            past.into_iter()
                .filter_map(DepthEdge::game)
                .chain(self.prefix().nearest()),
        );
        game.picker()
            .map_or(DepthPublic::Game(inner), |seat| DepthPublic::Pick(inner, seat))
    }

    fn secret(&self, game: &GameOf<Self>, turn: TurnOf<Self>) -> SecretOf<Self> {
        self.inner().secret(game.inner(), turn)
    }

    /// Prices the walker's replies as soon as they are all that is left.
    fn branches(&self, node: &Node<Self::F>) -> Branches<GameOf<Self>> {
        if node.game().awaits_reply() {
            Branches::new(node.index(), node.game().stake(self.price(node)), node.info().menu())
        } else {
            node.branches()
        }
    }
}
