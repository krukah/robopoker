use super::*;
use deuce::Hole;
use exact::*;
use kicker::*;
use mccfr::Line;
use mccfr::*;
use nesting::*;
use subgame::*;

/// What a live hand is solved over: concrete hands told apart at grain `G`, off-tree bets at their
/// real size, and the blueprint `P` for everything else.
pub type Live<'blueprint, P, H, G> = Exact<Nest<Trained<'blueprint, NlheEncoder<H>, P>>, G>;
/// The solve of a live hand, which players leave with any [`Bias`].
pub type LiveSolver<'blueprint, P, H, G> = SubgameSolver<Live<'blueprint, P, H, G>, { Bias::COUNT }>;
/// A choice in such a solve.
pub type LiveEdge = NestEdge<NlheEdge, Detour>;

impl<H> NlheEncoder<H>
where
    H: Hindsight,
{
    /// The solve of the decision `recall` has come to, against `blueprint`, by a hero whose `diary`
    /// holds the decisions of the hand it made some other way. It starts where the street did, so that
    /// everyone's bets since are choices of the solve.
    pub fn live<'blueprint, P, G>(
        &'blueprint self,
        blueprint: &'blueprint P,
        diary: &Diary<Hole>,
        recall: &Witness,
        seed: Seed,
    ) -> LiveSolver<'blueprint, P, H, G>
    where
        P: Clock<F = NlheInfo<H>> + Sync,
        G: Grain,
    {
        let ref root = recall.rewind(recall.opening());
        let entry = NlheGrid::entry(root, recall);
        Exact::new(Nest::new(Trained::new(self, blueprint), &entry), &entry.root(), diary.ranges(self, blueprint, root))
            .enter(entry, seed)
    }
}

impl NlheGrid {
    /// The way into a solve that starts at `root`, for the decision `recall` has come to since.
    pub fn entry(root: &Witness, recall: &Witness) -> Entry<NestGame<NlheGame>> {
        NestGame::entry(
            &Self::prefix(root),
            Line::new(
                NlheTurn::narrator(recall),
                NestGame::from(Twin::new(
                    NlheGame::from(root.head()),
                    Some(root.retold(root.history().last().copied()))
                        .filter(|told| *told != root.head())
                        .map(NlheGame::from),
                )),
                recall.walk().skip(root.actions().len()).map(Detour::read),
            ),
        )
    }
}
