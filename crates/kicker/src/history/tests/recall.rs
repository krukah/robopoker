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
    assert_eq!(recall.walk(), recall.walk(), "walk consumes no RNG");
}

/// `walk` is the canonical edge mapping: under the default `Snap` it agrees with
/// [`Recall::history`], so routing reach through it changes no edge semantics — it only
#[test]
fn walk_edges_match_history_under_default_snap() {
    let recall = Witness::initial(Game::root().dealer())
        .push(Action::Call(1))
        .push(Action::Check);
    let flop = recall.head().deck().deal(Street::Pref, &mut rand::rng());
    let recall = recall
        .push(Action::Draw(flop))
        .push(Action::Raise(6))
        .push(Action::Call(6));
    assert_eq!(
        recall.walk().into_iter().map(|s| s.edge()).collect::<Vec<_>>(),
        recall.history(),
        "canonical walk must reproduce the default-Snap edge path"
    );
}

/// Regression: under the default `Translation::Snap` (which is what `translation()` returns
/// when `init_translation` was never called), `Recall::history()` produces the same edge
#[test]
fn history_under_default_snap_matches_edgify_walk() {
    let recall = Witness::initial(Game::root().dealer())
        .push(Action::Call(1))
        .push(Action::Check);
    let flop = recall.head().deck().deal(Street::Pref, &mut rand::rng());
    let recall = recall
        .push(Action::Draw(flop))
        .push(Action::Raise(6))
        .push(Action::Call(6));
    let turn = recall.head().deck().deal(Street::Flop, &mut rand::rng());
    let recall = recall
        .push(Action::Draw(turn))
        .push(Action::Check)
        .push(Action::Raise(8));
    let translated = recall.history();
    let manual_edgify_walk = recall
        .states()
        .into_iter()
        .zip(recall.actions().iter())
        .scan(Subgame::default(), |past, (game, action)| {
            let edge = game.edgify(*action, past.aggression());
            *past = (*past).into_iter().chain(std::iter::once(edge)).collect();
            Some(edge)
        })
        .collect::<Vec<_>>();
    assert_eq!(translated, manual_edgify_walk, "default Snap must reproduce the historical edgify path");
}

/// Under the default `Snap`, `typed_history` emits every step as `Translated::Snap`, and
/// unwrapping those snaps reproduces `history` exactly.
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
        .typed_history()
        .into_iter()
        .map(pokerkit::Translated::snapped)
        .collect::<Vec<_>>();
    assert_eq!(unwound, recall.history(), "typed_history snaps must match history under default Snap");
}
