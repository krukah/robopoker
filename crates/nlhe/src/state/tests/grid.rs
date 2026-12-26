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
                .map(|d| d.1)
                .collect::<Vec<_>>(),
            witness.history().into_iter().map(NlheEdge::from).collect::<Vec<_>>()
        );
    });
}

#[test]
fn prefix_encodes_the_recall_subgame() {
    NlheGrid::hands().into_iter().for_each(|witness| {
        assert_eq!(
            NlhePublic::<Myopic>::at(&NlheGame::from(witness.head()), NlheGrid::prefix(&witness).nearest()).subgame(),
            witness.subgame()
        );
    });
}

/// Serving keys a live hand with [`NlhePublic::recalled`], training with
/// [`NlhePublic::at`]; any disagreement is a blueprint miss.
#[test]
fn live_keys_match_training_keys() {
    NlheGrid::hands()
        .into_iter()
        .filter(|w| w.head().turn().is_choice())
        .for_each(|witness| {
            let game = NlheGame::from(witness.head());
            let prefix = NlheGrid::prefix(&witness);
            assert_eq!(NlhePublic::<Gist>::recalled(&witness), NlhePublic::<Gist>::at(&game, prefix.nearest()));
            assert_eq!(NlhePublic::<Verbatim>::recalled(&witness), NlhePublic::<Verbatim>::at(&game, prefix.nearest()));
        });
}

/// Accepting a bet that translates to all-in calls it, and does not raise the rest in.
#[test]
fn a_translated_all_in_is_called() {
    let open = Game::root().actionize(Edge::Open(3));
    let call = Game::root().apply(open).actionize(Edge::Call);
    let reply = |bet: Action| {
        Witness::try_arrange(
            Turn::Choice(1),
            Arrangement::from(deuce::Street::Flop),
            vec![open, call, Action::Check, bet],
        )
        .expect("legal line")
        .reply(Edge::Shove)
    };
    assert_eq!(reply(Action::Raise(150)), Edge::Call);
    assert_eq!(reply(Action::Raise(6)), Edge::Shove);
}

/// A bet of any size is looked up where some on-tree bet would have led, menu and all. An
/// overbet read as the largest raise, beside the menu its own chips leave, is a miss.
#[test]
fn every_bet_keys_to_a_trained_reply() {
    let open = Game::root().actionize(Edge::Open(3));
    let call = Game::root().apply(open).actionize(Edge::Call);
    let line = [open, call, Action::Check];
    let seen = Arrangement::from(deuce::Street::Flop);
    let hand = |line: &[Action]| Witness::try_arrange(Turn::Choice(1), seen, line.to_vec()).expect("legal line");
    let before = hand(&line);
    let head = before.head();
    let reply = |bet: Action| NlhePublic::<Gist>::recalled(&hand(&[line.as_slice(), &[bet]].concat()));
    let trained = before
        .choices()
        .into_iter()
        .filter(Edge::is_aggro)
        .map(|edge| reply(head.snap(head.actionize(edge))))
        .collect::<Vec<_>>();
    (head.to_raise()..head.to_shove())
        .map(Action::Raise)
        .for_each(|bet| assert!(trained.contains(&reply(bet)), "{bet:?} keys off the tree"));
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
            let past = NlheGrid::descents(NlheRules::from(witness.root()), witness.actions().iter().copied())
                .collect::<Vec<_>>();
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
