//! Encoding for depth-limited frontier games.
use crate::*;
use mccfr::*;

/// Wraps a [`DepthSampler`] source, intercepting frontier chance nodes to inject continuation-
/// choice branches.
///
/// `prefix` is the action history from game root to subgame entry, prepended to every within-
/// tree path so blueprint lookups land on the info sets they were trained on. Internal player
/// and origin depth are read off [`DepthGame`] rather than stored here.
pub struct DepthEncoder<'blueprint, N, const D: usize>
where
    N: DepthSampler<D>,
{
    inner: &'blueprint N,
    prefix: Prefix<GameOf<N>>,
}

impl<'blueprint, N, const D: usize> DepthEncoder<'blueprint, N, D>
where
    N: DepthSampler<D>,
{
    pub fn new(inner: &'blueprint N, prefix: Prefix<GameOf<N>>) -> Self {
        Self { inner, prefix }
    }

    pub fn inner(&self) -> &N {
        self.inner
    }

    pub fn prefix(&self) -> &Prefix<GameOf<N>> {
        &self.prefix
    }

    /// A node's children, every edge its info set offers: continuation picks at a pending deal and
    /// for the reply to it, the inner menu elsewhere, nothing at terminal nodes. The reply's node
    /// first prices every pick. `F` may wrap this encoder's own info sets, as a world tag does.
    pub fn grow<F, R>(&self, node: &Node<F>, rng: &mut R) -> Branches<DepthGame<GameOf<N>, D>>
    where
        F: CfrInfo<X: CfrPublic<G = DepthGame<GameOf<N>, D>>>,
        R: rand::Rng + ?Sized,
    {
        let game = *node.game();
        match game.phase() {
            DepthPhase::Led(lead) => {
                Branches::new(node.index(), game.stake(self.price(node, *lead, rng)), node.info().menu())
            }
            DepthPhase::Delegate if !game.turn().is_terminal() => Branches::new(node.index(), game, node.info().menu()),
            _ => Branches::new(node.index(), game, std::iter::empty()),
        }
    }

    /// What each reply to `lead` is worth, rolled out from the prefix and then the subgame's own
    /// path to `node`.
    fn price<F, R>(&self, node: &Node<F>, lead: Continuation, rng: &mut R) -> Payoffs<D>
    where
        F: CfrInfo<X: CfrPublic<G = DepthGame<GameOf<N>, D>>>,
        R: rand::Rng + ?Sized,
    {
        let game = node.game();
        let mut local = node
            .filter_map(|Ascent(edge, parent)| edge.game().map(|edge| Descent(parent.game().turn(), edge)))
            .collect::<smallvec::SmallVec<[_; 16]>>();
        local.reverse();
        let ref walk = self.prefix().into_iter().chain(local).collect::<Prefix<_>>();
        let ref at = Horizon::new(walk, *game.inner(), game.internal());
        Payoffs::tabulate(|reply| self.inner().payoff(at, Picks::new(game.leader(), lead, reply), rng))
    }
}

impl<N, const D: usize> CfrSpec for DepthEncoder<'_, N, D>
where
    N: DepthSampler<D>,
{
    type F = DepthInfo<InfoOf<N>, D>;
}

impl<N, const D: usize> Encoding for DepthEncoder<'_, N, D>
where
    N: DepthSampler<D>,
{
    /// The inner public half from the path, then the subgame's prefix, tagged with the phase.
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

    /// The base game awaits a deal at a pick, so the picker's own hand is looked up by seat.
    fn secret(&self, game: &GameOf<Self>) -> SecretOf<Self> {
        if game.picker().is_some() {
            self.inner().holding(game.inner(), game.turn())
        } else {
            self.inner().secret(game.inner())
        }
    }

    fn branches(&self, node: &Node<Self::F>) -> Branches<GameOf<Self>> {
        self.grow(node, &mut rand::rng())
    }
}
