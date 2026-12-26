use super::super::witness::*;
use super::super::*;
use deuce::*;
use pokerkit::*;
use std::ops::Not;

/// initial recall: aligned, at preflop, empty (no decisions yet), reset is identity
#[test]
fn initial_invariants() {
    let r = Witness::initial(Turn::Choice(0));
    assert!(r.empty());
    assert!(r.aligned());
    assert_eq!(r.reset(), r);
    assert_eq!(r.seen().street(), Street::Pref);
    assert_eq!(r.head().street(), Street::Pref);
    assert_eq!(r.actions().len(), 0);
}

/// reset preserves pov and reveals, clears decisions back to just blinds
/// reset is idempotent: reset(reset(x)) == reset(x)
#[test]
fn reset_idempotent() {
    let r = Witness::initial(Turn::Choice(0))
        .push(Action::Call(1))
        .push(Action::Raise(5))
        .push(Action::Raise(20))
        .push(Action::Call(15));
    assert_eq!(r.reset(), r.reset().reset());
}

/// push then undo returns to original path length
#[test]
fn push_undo_inverse() {
    let r = Witness::initial(Turn::Choice(0));
    let a = r.head().legal().first().copied().expect("legal");
    assert_eq!(r.push(a).undo().subgame().length(), r.subgame().length());
}

/// `base()` returns `Game::default` with hero's hole cards; no blinds posted yet `root()` returns
/// game state after blinds are posted `head()` returns current state after applying all
#[test]
fn base_vs_root_vs_head() {
    let r = Witness::initial(Turn::Choice(0));
    let base = r.base();
    let root = r.root();
    let head = r.head();
    assert_eq!(base.street(), Street::Pref);
    assert_eq!(root.street(), Street::Pref);
    assert_eq!(head.street(), Street::Pref);
    assert_eq!(base.pot(), 0); // no blinds yet
    assert_eq!(root.pot(), Game::sblind() + Game::bblind()); // blinds posted
    assert_eq!(head.pot(), Game::sblind() + Game::bblind()); // same as root when empty
}

/// states reconstructs game states: [root, `after_action_0`, `after_action_1`, ..., head]
/// states length = actions length + 1 (root state plus one state per action)
#[test]
fn states_reconstruction() {
    let r = Witness::initial(Turn::Choice(0)).push(Action::Call(1));
    let states = r.states().collect::<Vec<_>>();
    assert_eq!(states.len(), r.actions().len() + 1);
    assert_eq!(states.first(), Some(&r.root()));
    assert_eq!(states.last(), Some(&r.head()));
    states
        .windows(2)
        .zip(r.actions().iter())
        .for_each(|(pair, &act)| assert_eq!(pair[1], pair[0].apply(act)));
}

/// subgame returns current street edges only
#[test]
fn subgame_current_street() {
    let r = Witness::initial(Turn::Choice(0));
    assert_eq!(r.subgame().length(), 0);
    let r = r.push(Action::Call(1));
    assert_eq!(r.subgame().length(), 1);
}

/// aligned: observation street matches draws in actions
/// From tuple uses `push()` which sprouts, so both approaches align
#[test]
fn alignment_check() {
    let obs = Observation::from(Street::Flop);
    let act = vec![
        Action::Call(1), //
        Action::Check,
    ];
    assert!(Witness::from((Turn::Choice(0), obs, act)).aligned());
    assert!(
        Witness::from((Turn::Choice(0), Arrangement::from(Street::Flop)))
            .push(Action::Call(1))
            .push(Action::Check)
            .aligned()
    );
}

/// behindness: `seen().street()` > `head().street()` means recall is behind
/// this is valid when user sets observation before adding all actions
#[test]
fn behindness_observation_ahead() {
    let behind = Witness::initial_with(Turn::Choice(0), Arrangement::from(Street::Turn), [STACK; N], 0);
    assert!(behind.seen().street() > behind.head().street()); // behind
    assert!(behind.aligned().not()); // not aligned until actions catch up
}

/// board length: pref=0, flop=3, turn=4, river=5
#[test]
fn board_by_street() {
    let r = Witness::from((Turn::Choice(0), Arrangement::from(Street::Rive)));
    assert_eq!(r.board().len(), 0);
    let r = r.push(Action::Call(1)).push(Action::Check);
    assert_eq!(r.board().len(), 3);
    let r = r.push(Action::Check).push(Action::Check);
    assert_eq!(r.board().len(), 4);
    let r = r.push(Action::Check).push(Action::Check);
    assert_eq!(r.board().len(), 5);
}

/// truncate cuts actions to specified street, then sprout advances if obs allows
/// to test pure truncation, use observation matching target street
#[test]
fn truncate_to_street() {
    let r = Witness::from((Turn::Choice(0), Arrangement::from(Street::Flop)))
        .push(Action::Call(1)) // P0 pref
        .push(Action::Check) // P1 pref -> flop
        .push(Action::Check) // P1 flop
        .push(Action::Check); // P0 flop (no turn, obs is flop)
    let t = r.truncate(Street::Pref);
    // sprout advances to flop since obs has flop cards
    assert_eq!(r.head().street(), Street::Flop);
    assert_eq!(t.head().street(), Street::Flop);
    assert!(t.actions().len() < r.actions().len());
}

/// decisions(street) returns non-blind, non-draw actions for that street
#[test]
fn decisions_per_street() {
    let r = Witness::from((Turn::Choice(0), Arrangement::from(Street::Flop)))
        .push(Action::Call(1))
        .push(Action::Check)
        .push(Action::Check)
        .push(Action::Check);
    assert_eq!(r.decisions(Street::Pref).len(), 2);
    assert_eq!(r.decisions(Street::Flop).len(), 2);
    assert!(r.decisions(Street::Pref).iter().all(Action::is_choice));
    assert!(r.decisions(Street::Flop).iter().all(Action::is_choice));
}

/// walk through all streets: P0 first preflop, P1 first postflop
#[test]
fn playability_all_streets() {
    let r = Witness::from((Turn::Choice(0), Arrangement::from(Street::Rive)));
    assert_eq!(r.head().turn(), Turn::Choice(0));
    assert_eq!(r.head().street(), Street::Pref);
    let r = r.push(Action::Call(1)).push(Action::Check);
    assert_eq!(r.head().street(), Street::Flop);
    assert_eq!(r.head().turn(), Turn::Choice(1));
    let r = r.push(Action::Check).push(Action::Check);
    assert_eq!(r.head().street(), Street::Turn);
    assert_eq!(r.head().turn(), Turn::Choice(1));
    let r = r.push(Action::Check).push(Action::Check);
    assert_eq!(r.head().street(), Street::Rive);
    assert_eq!(r.head().turn(), Turn::Choice(1));
    assert!(r.aligned());
}

/// when not hero's turn, `head().turn()` != pov
#[test]
fn playability_not_our_turn() {
    let r = Witness::from((Turn::Choice(0), Arrangement::from(Street::Pref))).push(Action::Call(1));
    assert_eq!(r.head().turn(), Turn::Choice(1));
}

/// from Arrangement starts with empty actions (blinds in root)
#[test]
fn from_arrangement_empty_actions() {
    let r = Witness::from((Turn::Choice(0), Arrangement::from(Street::Pref)));
    assert_eq!(r.actions().len(), 0);
    // but root() has blinds posted
    assert_eq!(r.root().pot(), Game::sblind() + Game::bblind());
}

/// from tuple stores only provided actions (no blinds)
#[test]
fn from_tuple_stores_actions() {
    let obs = Observation::from(Street::Pref);
    let act = vec![
        Action::Call(1), //
    ];
    let r = Witness::from((Turn::Choice(0), obs, act.clone()));
    assert_eq!(r.actions().len(), act.len());
    // all_actions() includes blinds for display
    assert_eq!(r.complete().len(), Game::blinds().len() + act.len());
}

/// replace swaps arrangement, updates draw actions
#[test]
fn replace_swaps_arrangement() {
    let obs = Observation::from(Street::Flop);
    let act = vec![
        Action::Call(1), //
        Action::Check,
    ];
    let old = Witness::from((Turn::Choice(0), obs, act));
    let new = old.replace(Arrangement::from(Street::Flop));
    assert_ne!(new.seen(), old.seen());
    assert_eq!(new.turn(), old.turn());
}

/// revealed(street) returns cards for that street
#[test]
fn revealed_per_street() {
    let r = Witness::from((Turn::Choice(0), Arrangement::from(Street::Turn)));
    assert_eq!(r.revealed(Street::Flop).len(), 3);
    assert_eq!(r.revealed(Street::Turn).len(), 1);
    assert_eq!(r.revealed(Street::Rive).len(), 0);
}

/// empty: no decisions beyond blinds
#[test]
fn empty_means_no_decisions() {
    assert!(Witness::initial(Turn::Choice(0)).empty());
    assert!(Witness::initial(Turn::Choice(0)).push(Action::Call(1)).empty().not());
}

/// aggression counts trailing aggressive edges
#[test]
fn aggression_counts_trailing() {
    let obs = Observation::from(Street::Pref);
    let act = vec![
        Action::Raise(4), //
        Action::Raise(8),
    ];
    let r = Witness::from((Turn::Choice(0), obs, act));
    assert_eq!(
        r.aggression(),
        r.subgame()
            .into_iter()
            .rev()
            .take_while(Edge::is_choice)
            .filter(Edge::is_aggro)
            .count()
    );
}

/// choices returns nonempty abstracted edges
#[test]
fn choices_nonempty() {
    assert!(
        Witness::from((Turn::Choice(0), Arrangement::from(Street::Pref)))
            .choices()
            .length()
            > 0
    );
}

/// `can_play`: hero's turn and at observation street
#[test]
fn can_play_conditions() {
    let r = Witness::from((Turn::Choice(0), Arrangement::from(Street::Pref)));
    assert_eq!(r.can_play(), r.turn() == Turn::Choice(0)); // can_play iff pov matches head's turn
    let s = r.push(Action::Call(1));
    assert_eq!(s.can_play(), s.turn() == Turn::Choice(1)); // after P0 acts, it's P1's turn
}

/// `can_undo`: false at initial, true after push
#[test]
fn can_undo_conditions() {
    let r = Witness::initial(Turn::Choice(0));
    assert!(r.can_undo().not());
    assert!(r.push(Action::Call(1)).can_undo());
}

/// `can_push`: legal actions pass, illegal fail
#[test]
fn can_push_conditions() {
    let r = Witness::initial(Turn::Choice(0));
    assert!(r.can_push(&Action::Call(1)));
    assert!(r.can_push(&Action::Check).not());
}

/// `try_arrange` preserves the exact arrangement through street advances
#[test]
fn try_arrange_preserves_arrangement() {
    let arr = Arrangement::from(Street::Rive);
    let recall =
        Witness::try_arrange(Turn::Choice(0), arr, vec![Action::Call(1), Action::Check, Action::Check, Action::Check])
            .unwrap();
    assert_eq!(recall.arr(), arr);
    assert_eq!(recall.revealed(Street::Flop), arr.revealed(Street::Flop));
    assert_eq!(recall.revealed(Street::Turn), arr.revealed(Street::Turn));
}

/// `try_build` and `try_arrange` agree when given the same observation
#[test]
fn try_build_matches_try_arrange_from_obs() {
    let obs = Observation::from(Street::Flop);
    let actions = vec![Action::Call(1), Action::Check];
    let from_build = Witness::try_build(Turn::Choice(0), obs, actions.clone()).unwrap();
    let from_arrange = Witness::try_arrange(Turn::Choice(0), Arrangement::from(obs), actions).unwrap();
    assert_eq!(from_build, from_arrange);
}

/// Draw actions inserted by sprout match the arrangement's revealed cards
#[test]
fn from_street_stops_at_the_first_decision_there() {
    Street::all().into_iter().for_each(|street| {
        let witness = Witness::from(street);
        assert_eq!(witness.head().street(), street);
        assert_eq!(witness.head().turn(), witness.turn());
        assert!(witness.actions().iter().all(|action| !matches!(action, Action::Fold)));
    });
}

#[test]
fn sprout_draws_match_arrangement() {
    let arr = Arrangement::from(Street::Rive);
    let recall = Witness::try_arrange(Turn::Choice(0), arr, vec![Action::Call(1), Action::Check]).unwrap();
    let draws: Vec<Hand> = recall.actions().iter().copied().filter_map(Action::hand).collect();
    assert_eq!(draws.len(), 1);
    assert_eq!(draws[0], Hand::from(arr.revealed(Street::Flop)));
}

/// Every seat holds a distinct hand, and no seat holds a board card. Hero's pocket used to
/// be dealt into all of them, which put the same card in two hands and on the felt twice.
#[test]
fn base_deals_every_seat_off_the_remaining_deck() {
    let arr = Arrangement::from(Street::Rive);
    let base = Witness::try_arrange(Turn::Choice(0), arr, vec![Action::Call(1), Action::Check])
        .unwrap()
        .base();
    let dealt = base
        .seats()
        .iter()
        .flat_map(|seat| Hand::from(seat.cards()))
        .chain(arr.public())
        .collect::<Vec<Card>>();
    assert_eq!(Hand::from(dealt.clone()).size() as usize, dealt.len(), "duplicate card across seats or board");
    assert_eq!(Hand::from(base.seats()[0].cards()), Hand::from(arr.pocket()), "hero keeps the pocket it was dealt");
}

/// `head` is re-derived on every read, so the opponent fill must not
/// vary between two reads of the same witness.
#[test]
fn base_is_deterministic() {
    let recall = Witness::try_arrange(Turn::Choice(0), Arrangement::from(Street::Flop), vec![Action::Call(1)]).unwrap();
    assert_eq!(recall.base(), recall.base());
    assert_eq!(recall.head(), recall.head());
}
