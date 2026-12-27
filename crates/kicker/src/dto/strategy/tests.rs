use crate::*;
use deuce::Observation;
use deuce::Street;
use pokerkit::N;
use std::time::Duration;

/// A bet the blueprint took for all-in is one it answers all-in or not at all, and that is a call. A
/// solve knew the real bet, so there an all-in is one.
#[test]
fn a_blueprint_is_read_in_the_words_it_was_told() {
    let open = Game::root().actionize(Edge::Open(3));
    let call = Game::root().apply(open).actionize(Edge::Call);
    let ref recall = Witness::try_arrange(
        Turn::Choice(1),
        Arrangement::from(Street::Flop),
        vec![open, call, Action::Check, Action::Raise(150)],
    )
    .expect("legal line");
    let told = [(Edge::Fold, 0.4), (Edge::Shove, 0.6)];
    let answer = ApiSolved::blueprint(
        ApiStrategy {
            history: recall.subgame(),
            present: Abstraction::from(0u16),
            choices: told.iter().map(|(edge, _)| *edge).collect(),
            field: recall.head().field(),
            spr: recall.head().geometry().tag(),
            accumulated: told.into_iter().collect(),
            visits: told.iter().map(|(edge, _)| (*edge, 7)).collect(),
            payoff: 0.0,
        },
        Duration::ZERO,
    );
    let solved = ApiSolved {
        kind: Kind::Solve,
        ..answer.clone()
    };
    let read = |answer: ApiSolved| answer.played(recall).policy().accumulated().clone();
    assert!(
        read(answer.clone())
            .into_iter()
            .eq([(Edge::Fold, 0.4), (Edge::Call, 0.6)])
    );
    assert!(read(solved).into_iter().eq(told));
    assert_eq!(answer.played(recall).policy().visits().get(&Edge::Call), Some(&7));
}

/// The button moves every hand, so a request says who has it: the server must find the same seat to act.
#[test]
fn a_request_is_the_hand_it_was_made_from() {
    let hole = Arrangement::from(Observation::from(Street::Pref));
    let seen = |pov| Witness::initial_with(pov, hole, [180; N], 1);
    let hand = seen(seen(Turn::Choice(0)).head().turn());
    assert!(hand.can_play());
    assert!(Witness::try_from(&GetPolicy::from(&hand)).is_ok_and(|asked| asked == hand));
}
