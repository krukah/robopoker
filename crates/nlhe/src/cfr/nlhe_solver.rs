use super::*;
use deuce::Hand;
use deuce::HandIterator;
use deuce::Hole;
use deuce::Observation;
use kicker::*;
use mccfr::*;
use pokerkit::*;
use std::collections::BTreeMap;
use subgame::Exact;
use subgame::*;

/// `N` over concrete hands, at the live solver's depth.
pub type ExactNlhe<'source, N, G> = Exact<'source, N, G, { pokerkit::FRONTIER_LEAVES }>;
/// The live re-solver over such a source.
pub type ExactSolver<'source, N, G> =
    SubGameSolver<'source, { pokerkit::N_WORLDS }, { pokerkit::FRONTIER_LEAVES }, ExactNlhe<'source, N, G>>;

/// The off-tree source over solver `T`'s blueprint.
pub type NestOf<'source, T> = Nest<'source, T, { pokerkit::FRONTIER_LEAVES }>;

/// Hold'em queries and subgame solvers over a blueprint: range posteriors, per-hand strategies,
/// and the depth-limited, safe, combined and nested re-solvers rooted at a live decision.
pub trait NlheSolver<H = Myopic>:
    Solver<F = NlheInfo<H>, N = NlheEncoder<H>>
    + DepthSampler<{ pokerkit::FRONTIER_LEAVES }, Blueprint: Clock>
    + Redeal
    + Sighted<Hand = Hole>
where
    H: Hindsight,
{
    /// The source an off-tree raise is solved over: hero's menu gains the literal `offtree` amount.
    /// `recall` must be rolled back to *before* the off-tree action, here and in
    /// [`Self::adapt_nested`].
    fn nest(&self, recall: &Witness, offtree: Action) -> NestOf<'_, Self> {
        Nest::new(self, Detour::new(&recall.head(), offtree, recall.subgame().aggression()))
    }

    /// `nest` over concrete hands, dealt from the ranges `recall` leaves.
    fn nested<'source, G>(
        &self,
        nest: &'source NestOf<'source, Self>,
        recall: &Witness,
    ) -> ExactNlhe<'source, NestOf<'source, Self>, G>
    where
        G: Grain,
    {
        Exact::new(nest, &nest.entry(NlheGame::from(recall.head())), self.encoder().ranges(self.profile(), recall))
    }

    /// Modicum-style nested subgame solver, over [`Self::nested`] at `recall`.
    fn adapt_nested<'source, G>(
        &self,
        nest: &'source ExactNlhe<'source, NestOf<'source, Self>, G>,
        recall: &Witness,
    ) -> ExactSolver<'source, NestOf<'source, Self>, G>
    where
        G: Grain,
    {
        SubGameSolver::new(
            nest,
            nest.holder(NlheTurn::narrator(recall)),
            nest.holder(NlheTurn::opponent(recall)),
            nest.inner().recall(&NlheGrid::recall(recall)),
        )
    }

    /// The info set at a live hand's current decision.
    fn key(&self, recall: &Witness) -> NlheInfo<H> {
        NlheInfo::from((recall, self.encoder().abstraction(&recall.seen())))
    }

    /// The info set a solve rooted at `recall` keeps the hero's decision under: [`Self::key`]
    /// with the menu the real stacks leave.
    fn rooted(&self, recall: &Witness) -> NlheInfo<H> {
        NlheInfo::new(
            NlhePublic::at(&NlheGame::from(recall.head()), NlheGrid::prefix(recall).nearest()),
            NlheSecret::from(self.encoder().abstraction(&recall.seen())),
        )
    }

    /// Combined safe + depth-limited subgame solver, over [`Self::exact`] at `recall`.
    fn adapt_full<'source, G>(
        &self,
        exact: &'source ExactNlhe<'source, Self, G>,
        recall: &Witness,
    ) -> ExactSolver<'source, Self, G>
    where
        G: Grain,
    {
        SubGameSolver::new(
            exact,
            exact.holder(NlheTurn::narrator(recall)),
            exact.holder(NlheTurn::opponent(recall)),
            NlheGrid::recall(recall),
        )
    }

    /// This blueprint over concrete hands, dealt from the ranges `recall` leaves.
    fn exact<G>(&self, recall: &Witness) -> ExactNlhe<'_, Self, G>
    where
        G: Grain,
    {
        Exact::new(self, &NlheGame::from(recall.head()), self.encoder().ranges(self.profile(), recall))
    }

    /// How many of `subject`'s own decisions [`Suppose::reach`] multiplies
    /// over. Card-independent — the action history is fixed — so a single
    /// count describes the whole posterior. Zero means every candidate hand
    /// got an empty product, and [`Self::observations`] is reporting the
    /// uniform prior over `deck − board`, not anything the blueprint learned.
    fn decisions(&self, recall: &Witness, subject: NlheTurn) -> usize {
        recall
            .plays()
            .filter(|ply| NlheTurn::from(ply.seat()) == subject)
            .count()
    }

    /// Blueprint policy for every concrete private holding still compatible
    /// with the public board. A client may then fold suit-distinct combos
    /// into its 169-cell range grid without erasing board-specific strategy.
    fn strategies(&self, recall: &Witness) -> Vec<Combo> {
        let board = *recall.seen().public();
        HandIterator::from((2, board))
            .map(|hole| Observation::from((hole, board)))
            .map(|seen| Combo::new(seen, self.combo(&NlheInfo::from((recall, self.encoder().abstraction(&seen))))))
            .collect()
    }

    /// How the blueprint plays each choice at `info`.
    fn combo(&self, info: &NlheInfo<H>) -> BTreeMap<Edge, Probability> {
        info.choices()
            .into_iter()
            .map(|edge| (edge, self.profile().averaged_policy(info, &NlheEdge::from(edge))))
            .collect()
    }

    /// Normalized hole-card-level posterior over `subject`'s hand — the shared body of
    /// `/strategy/range` ([`NlheTurn::opponent`]) and `/strategy/signalled`
    /// ([`NlheTurn::narrator`]). Clients care about hole cards rather than the buckets CFR
    /// solves at, so there is no projection.
    fn observations(&self, recall: &Witness, subject: NlheTurn) -> Posterior<Observation> {
        let board = *recall.seen().public();
        self.encoder()
            .candidates(recall, NlheTurn::narrator(recall))
            .map(|hole| {
                Scored(
                    Observation::from((Hand::from(hole), board)),
                    self.encoder().reach(self.profile(), recall, subject, hole),
                )
            })
            .collect::<Posterior<_>>()
            .normalize()
    }
}

impl<H, R, W, S> NlheSolver<H> for Tabular<NlheEncoder<H>, R, W, S, 128>
where
    H: Hindsight,
    R: RegretSchedule,
    W: WeightSchedule,
    S: SamplingScheme,
{
}
