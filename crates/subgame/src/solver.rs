//! Subgame solver: range-dealt re-solving down to depth-limited frontiers.
//!
//! `step()` samples a world from the belief distribution, restricts the observed game state
//! through [`Stratum::restrict`], and runs standard CFR on the resulting tree. World separation
//! comes from [`WorldInfo`] tagging and frontier evaluation from [`DepthGame`] wrapping.
use crate::*;
use mccfr::units::Probability;
use mccfr::units::Utility;
use mccfr::*;

/// The live re-solver: both hands dealt from their ranges, and every deal a frontier.
pub struct SubGameSolver<'blueprint, const W: usize, const L: usize, N>
where
    N: DepthSampler<L, Blueprint: Clock>,
{
    encoder: SubGameEncoder<'blueprint, N, L>,
    profile: SubGameProfile<'blueprint, N::Blueprint, L>,
    own: HolderOf<N, W>,
    foe: HolderOf<N, W>,
    recall: CfrRecall<GameOf<N>>,
}

impl<'blueprint, const W: usize, const L: usize, N> SubGameSolver<'blueprint, W, L, N>
where
    N: Redeal + DepthSampler<L, Blueprint: Clock>,
{
    /// `own` is the internal player as the external one sees it; `foe` the reverse.
    pub fn new(source: &'blueprint N, own: HolderOf<N, W>, foe: HolderOf<N, W>, recall: CfrRecall<GameOf<N>>) -> Self {
        assert_ne!(own.turn(), foe.turn(), "a subgame has one holder per seat");
        Self {
            encoder: SubGameEncoder::new(source, recall.descents().clone(), foe.sample(&mut rand::rng())),
            profile: Overlay::from(View::new(source.blueprint())),
            own,
            foe,
            recall,
        }
    }

    pub fn into_profile(self) -> SubGameProfile<'blueprint, N::Blueprint, L> {
        self.profile
    }

    fn encoder_mut(&mut self) -> &mut SubGameEncoder<'blueprint, N, L> {
        &mut self.encoder
    }

    fn own(&self) -> &HolderOf<N, W> {
        &self.own
    }

    fn foe(&self) -> &HolderOf<N, W> {
        &self.foe
    }

    fn recall(&self) -> &CfrRecall<GameOf<N>> {
        &self.recall
    }

    /// The entry with both hands dealt. The external player always trains against the internal
    /// player's whole range, never the live hand, which it cannot see. The internal player
    /// trains its live hand half the time, since that is the one the harvest reads.
    fn deal<R>(&self, world: World, rng: &mut R) -> DepthGame<GameOf<N>, L>
    where
        N: Sync,
        N::Blueprint: Sync,
        R: rand::Rng + ?Sized,
    {
        let source = self.encoder().inner();
        let walker = self.profile().walker();
        let game = self.foe().stratum(world).restrict(source, &self.recall().game(), rng);
        let game = if walker == self.foe().turn() || rng.random::<bool>() {
            self.own().stratum(self.own().sample(rng)).restrict(source, &game, rng)
        } else {
            game
        };
        DepthGame::new(game, self.own().turn(), walker)
    }
}

impl<const W: usize, const L: usize, N> SubGameSolver<'_, W, L, N>
where
    N: Redeal + DepthSampler<L, Blueprint: Clock> + Sync,
    N::Blueprint: Sync,
{
    /// One world's share of a harvest.
    fn reap(&self, info: InfoOf<Self>) -> impl Iterator<Item = Reaped<EdgeOf<N>>> + '_ {
        self.profile()
            .averaged_strategy(&info)
            .into_iter()
            .filter_map(move |Scored(ref edge, policy)| {
                Some(Reaped::new(
                    edge.game()?,
                    policy / W as Probability,
                    self.profile().cum_visits(&info, edge),
                    self.profile().action_value(&info, edge) / W as Utility,
                    self.profile().cum_regret(&info, edge).max(0.0),
                ))
            })
    }
}

impl<const W: usize, const L: usize, N> CfrSpec for SubGameSolver<'_, W, L, N>
where
    N: Redeal + DepthSampler<L, Blueprint: Clock> + Sync,
    N::Blueprint: Sync,
{
    type F = WorldInfo<DepthInfo<InfoOf<N>, L>>;
}

impl<'blueprint, const W: usize, const L: usize, N> Grower for SubGameSolver<'blueprint, W, L, N>
where
    N: Redeal + DepthSampler<L, Blueprint: Clock> + Sync,
    N::Blueprint: Sync,
{
    type P = SubGameProfile<'blueprint, N::Blueprint, L>;
    type N = SubGameEncoder<'blueprint, N, L>;
    type S = ExternalSampling;

    fn encoder(&self) -> &Self::N {
        &self.encoder
    }

    fn profile(&self) -> &Self::P {
        &self.profile
    }

    /// Dealt afresh for every tree, so a batch covers many hands.
    fn root(&self) -> GameOf<Self> {
        self.deal(self.encoder().world(), &mut rand::rng())
    }
}

impl<const W: usize, const L: usize, N> Solver for SubGameSolver<'_, W, L, N>
where
    N: Redeal + DepthSampler<L, Blueprint: Clock> + Sync,
    N::Blueprint: Sync,
{
    type R = SummedRegret;
    type W = LinearWeight;

    fn batch_size() -> usize {
        SubgameHyperParams::get().batch()
    }

    fn advance(&mut self) {
        self.storage().increment();
    }

    fn storage(&mut self) -> &mut Self::P {
        &mut self.profile
    }

    fn apply(&mut self, updates: Batch<Self::F>) {
        self.storage().absorb::<Self::R, Self::W>(&updates);
    }

    /// One world per batch: its trees share the encoder that tags them.
    fn step(&mut self) {
        let world = self.foe().sample(&mut rand::rng());
        self.encoder_mut().with_world(world);
        self.apply(self.batch());
        self.profile().metrics().into_iter().for_each(Metrics::inc_epoch);
        self.advance();
    }
}

impl<const W: usize, const L: usize, N> Harvest for SubGameSolver<'_, W, L, N>
where
    N: Redeal + DepthSampler<L, Blueprint: Clock> + Sync,
    N::Blueprint: Sync,
{
    type Base = InfoOf<N>;

    /// The mean over the worlds, each of which learned the decision alone.
    fn harvest(&self, base: InfoOf<N>) -> Harvested<EdgeOf<N>> {
        World::all::<W>()
            .map(|world| base.game::<L>().world(world))
            .flat_map(|info| self.reap(info))
            .collect()
    }
}
