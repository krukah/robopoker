use crate::*;
use deuce::Street;

/// The board must survive the walk.
#[test]
fn walk_preserves_the_dealt_board() {
    let recall = Witness::initial(Game::root().dealer())
        .push(Action::Call(1))
        .push(Action::Check);
    let flop = recall.head().deck().deal(Street::Pref, &mut rand::rng());
    let recall = recall.push(Action::Draw(flop)).push(Action::Check);
    let after = recall.walk().last().expect("nonempty walk").game();
    assert_eq!(
        after.board_cards().into_iter().collect::<deuce::Hand>(),
        flop,
        "walk must carry the actually-dealt flop, not a re-deal"
    );
    assert!(recall.walk().eq(recall.walk()), "walk consumes no RNG");
}

/// Under `Snap`, `typed_history` reproduces the default `history` exactly.
#[test]
fn typed_history_under_default_snap_matches_history() {
    let recall = Witness::initial(Game::root().dealer())
        .push(Action::Call(1))
        .push(Action::Check);
    let flop = recall.head().deck().deal(Street::Pref, &mut rand::rng());
    let recall = recall
        .push(Action::Draw(flop))
        .push(Action::Raise(6))
        .push(Action::Call(6));
    let unwound = recall
        .typed_history::<pokerkit::Snap>()
        .into_iter()
        .map(pokerkit::Translated::snapped)
        .collect::<Vec<_>>();
    assert_eq!(unwound, recall.history(), "typed_history snaps must match history under default Snap");
}
