use crate::*;
use deuce::Street;
use kicker::*;
use mccfr::*;
use pokerkit::Arbitrary;

impl NlheGrid {
    /// Random on-grid hands, plus one with a raise war on the flop.
    fn hands() -> Vec<Witness> {
        let witness = Witness::initial(Game::root().dealer())
            .push(Action::Call(1))
            .push(Action::Check);
        let flop = witness.head().deck().deal(Street::Pref, &mut rand::rng());
        let raised = witness
            .push(Action::Draw(flop))
            .push(Action::Raise(6))
            .push(Action::Raise(18))
            .push(Action::Call(12));
        (0..1 << 8)
            .map(|_| Witness::from(Street::random()))
            .chain(std::iter::once(raised))
            .collect()
    }
}

#[test]
fn descents_match_recall_history() {
    NlheGrid::hands().into_iter().for_each(|witness| {
        assert_eq!(
            NlheGrid::descents(NlheRules::from(witness.root()), witness.actions().iter().copied())
                .into_iter()
                .map(|d| d.1)
                .collect::<Vec<_>>(),
            witness.history().into_iter().map(NlheEdge::from).collect::<Vec<_>>()
        );
    });
}

#[test]
fn subgame_matches_recall_subgame() {
    NlheGrid::hands().into_iter().for_each(|witness| {
        assert_eq!(
            NlheGrid::subgame(&witness).iter().map(|d| d.1).collect::<Vec<_>>(),
            witness.subgame().into_iter().map(NlheEdge::from).collect::<Vec<_>>()
        );
    });
}

/// The law along each hand's own path, for edges whose chips were legal as given: the
/// min-raise lift and the stack cap are where NLHE's grid is not a congruence.
#[test]
fn refine_then_coarsen_is_identity() {
    NlheGrid::hands()
        .into_iter()
        .filter(|w| w.head().turn() != Turn::Terminal && w.head().turn() != Turn::Chance)
        .for_each(|witness| {
            let rules = NlheRules::from(witness.head());
            let past = NlheGrid::descents(NlheRules::from(witness.root()), witness.actions().iter().copied());
            let game = witness.head();
            witness
                .choices()
                .into_iter()
                .filter(|edge| edge.is_choice() && game.snap(game.actionize(*edge)) == game.actionize(*edge))
                .map(NlheEdge::from)
                .for_each(|edge| {
                    let exact = NlheGrid::refine(&rules, edge);
                    assert_eq!(
                        NlheGrid::coarsen(&rules, past.iter().rev().map(|d| d.1), exact),
                        edge,
                        "{edge:?} → {exact:?}"
                    );
                });
        });
}
