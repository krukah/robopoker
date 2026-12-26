//! The NLHE bet grid as an approximation of the pure game.
use super::*;
use kicker::*;
use mccfr::*;
use subgame::CfrRecall;

/// Chips coarsen to the nearest bet-grid edge under the process-wide [`pokerkit::Translation`];
/// dealt cards coarsen to [`Edge::Draw`]. The grid depends on trailing aggression, which this
/// counts from the path rather than storing in the state.
pub struct NlheGrid;

impl NlheGrid {
    /// Every descent of a recorded hand: a subgame solve's prefix, which the
    /// [`pokerkit::Lookback`] may read past the current street.
    pub fn prefix<R>(recall: &R) -> Prefix<NlheGame>
    where
        R: Recall,
    {
        Self::descents(NlheRules::from(recall.root()), recall.actions().iter().copied()).collect()
    }

    /// The way into a subgame solve rooted where `recall` ends.
    pub fn recall<R>(recall: &R) -> CfrRecall<NlheGame>
    where
        R: Recall,
    {
        CfrRecall::new(Self::prefix(recall), NlheGame::from(recall.head()))
    }
}

impl Approximation for NlheGrid {
    type R = NlheRules;
    type E = NlheEdge;

    fn coarsen<P>(r: &NlheRules, past: P, m: Action) -> NlheEdge
    where
        P: IntoIterator<Item = NlheEdge>,
    {
        let depth = past
            .into_iter()
            .take_while(NlheEdge::is_choice)
            .filter(NlheEdge::is_aggro)
            .count();
        NlheEdge::from(r.as_ref().approximate(m, depth))
    }

    fn refine(r: &NlheRules, e: NlheEdge) -> Action {
        let game = r.as_ref();
        if e.is_chance() {
            game.reveal(&mut rand::rng())
        } else {
            game.snap(game.actionize(Edge::from(e)))
        }
    }
}
