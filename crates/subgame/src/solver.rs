use crate::*;
use mccfr::*;
use rand::Rng;

/// What a solve over `N` has learned so far, on top of the blueprint `N` reads.
pub type SubgameProfile<N, const D: usize> = Overlay<View<<N as Source>::Blueprint, DepthLens<InfoOf<N>, D>>>;

/// Re-solves a live hand: every player dealt from its range at the [`Entry`], play followed to a
/// horizon, and the blueprint's word taken for the rest, under any of `D` continuations.
pub struct SubgameSolver<N, const D: usize>
where
    N: Source + Redeal,
{
    encoder: DepthEncoder<N, D>,
    profile: SubgameProfile<N, D>,
    ranges: Vec<RangeOf<N>>,
    entry: Entry<GameOf<N>>,
    deals: usize,
    seed: Seed,
}

impl<N, const D: usize> SubgameSolver<N, D>
where
    N: Source + Redeal,
{
    /// `ranges` holds what every player has as the others see it, the hero included. Two solves
    /// from one `seed` agree after as many steps.
    pub fn new<I>(source: N, entry: Entry<GameOf<N>>, ranges: I, seed: Seed) -> Self
    where
        I: IntoIterator<Item = RangeOf<N>>,
    {
        const { assert!(0 < D && D <= N::PICKS, "a solve can offer only what its source can price") };
        let mut ranges = ranges.into_iter().collect::<Vec<_>>();
        ranges.sort_by_key(|Range(turn, _)| *turn == entry.hero());
        assert_eq!(ranges.len(), <TurnOf<N>>::players(), "every player has one range");
        let view = View::new(source.blueprint());
        let line = Self::line(&entry);
        let encoder = DepthEncoder::new(source, entry.past().clone(), seed);
        let played = encoder
            .choices(line.steps(line.root()))
            .map(|choice| (choice.info().public(), *choice.edge()))
            .collect::<Vec<_>>();
        Self {
            encoder,
            profile: Overlay::new(view, played),
            ranges,
            entry,
            deals: 0,
            seed,
        }
    }

    /// Solves through `deals` more deals before stopping, rather than at the next one.
    #[must_use]
    pub fn through(self, deals: usize) -> Self {
        assert!(deals <= N::REACH, "the source's encoding does not hold past {} deals", N::REACH);
        Self { deals, ..self }
    }

    pub fn source(&self) -> &N {
        self.encoder.inner()
    }

    pub fn into_profile(self) -> SubgameProfile<N, D> {
        self.profile
    }

    /// What the solve learned at the decision it was for, held with `secret`, or `None` if no tree
    /// ever got there.
    pub fn harvest(&self, secret: SecretOf<N>) -> Option<Harvested<EdgeOf<N>>> {
        let ref info = self.decision(secret);
        info.menu()
            .map(|ref edge| self.profile().cum_visits(info, edge))
            .max()
            .filter(|visits| *visits > 0)
            .map(|visits| Harvested::new(visits, self.reap(info)))
    }

    /// What the solve plays at the decision it was for with any `secret` at all, which is what the
    /// blueprint does where no tree got to it.
    pub fn strategy(&self, secret: SecretOf<N>) -> impl Iterator<Item = Scored<EdgeOf<N>>> {
        self.profile()
            .averaged_strategy(&self.decision(secret))
            .into_iter()
            .filter_map(|Scored(edge, policy)| Some(Scored(edge.game()?, policy)))
    }

    fn decision(&self, secret: SecretOf<N>) -> InfoOf<Self> {
        let line = Self::line(self.entry());
        <InfoOf<Self>>::join(self.encoder().public(&line.head(), line.edges().iter().rev().copied()), secret)
    }

    fn reap(&self, info: &InfoOf<Self>) -> impl Iterator<Item = Reaped<EdgeOf<N>>> {
        self.profile()
            .averaged_strategy(info)
            .into_iter()
            .filter_map(|Scored(ref edge, policy)| {
                Some(Reaped::new(
                    edge.game()?,
                    policy,
                    self.profile().action_value::<<Self as Solver>::R>(info, edge),
                    self.profile().mean_regret::<<Self as Solver>::R>(info, edge),
                ))
            })
    }

    /// The entry's line as the solve plays it. It really happened, so no horizon cuts it short.
    fn line(entry: &Entry<GameOf<N>>) -> Line<GameOf<Self>> {
        Line::new(
            entry.hero(),
            DepthGame::new(entry.root(), entry.hero(), usize::MAX),
            entry.line().edges().iter().copied().map(DepthEdge::Game),
        )
    }

    fn entry(&self) -> &Entry<GameOf<N>> {
        &self.entry
    }

    fn ranges(&self) -> &[RangeOf<N>] {
        &self.ranges
    }

    fn deals(&self) -> usize {
        self.deals
    }

    fn seed(&self) -> Seed {
        self.seed
    }
}

impl<N, const D: usize> CfrSpec for SubgameSolver<N, D>
where
    N: Source + Redeal,
{
    type F = DepthInfo<InfoOf<N>, D>;
}

impl<N, const D: usize> Grower for SubgameSolver<N, D>
where
    N: Source + Redeal,
{
    type P = SubgameProfile<N, D>;
    type N = DepthEncoder<N, D>;
    type S = ExternalSampling;

    fn encoder(&self) -> &Self::N {
        &self.encoder
    }

    fn profile(&self) -> &Self::P {
        &self.profile
    }

    /// Every hand dealt afresh, so a batch covers many. The others always train against the hero's
    /// whole range, since they cannot see its hand. The hero trains that hand half the time, since
    /// it is the one the harvest reads.
    fn root(&self, id: usize) -> GameOf<Self> {
        let ref mut rng = self.seed().rng(id);
        let hero = self.entry().hero();
        let walker = self.profile().walker();
        let live = walker == hero && rng.random::<bool>();
        DepthGame::new(
            self.ranges()
                .iter()
                .filter(|Range(turn, _)| !live || *turn != hero)
                .fold(self.entry().root(), |game, range| self.source().restrict(&game, range, rng)),
            walker,
            self.deals(),
        )
    }
}

impl<N, const D: usize> Solver for SubgameSolver<N, D>
where
    N: Source + Redeal,
{
    type R = LinearRegret;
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
}
