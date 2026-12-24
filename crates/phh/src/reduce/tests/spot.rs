use super::super::spot::*;
use crate::*;
use deuce::*;
use kicker::*;

const DEAL: &str = "'d dh p1 TcQc', 'd dh p2 8s4c', 'd dh p3 9c3d', \
                    'd dh p4 Ah4h', 'd dh p5 Th5s', 'd dh p6 6c7s'";

impl Spot {
    fn hand(actions: &str) -> (Record, Outcome) {
        let text = format!(
            "variant = 'NT'\nantes = [0, 0, 0, 0, 0, 0]\n\
             blinds_or_straddles = [50, 100, 0, 0, 0, 0]\nmin_bet = 100\n\
             starting_stacks = [10000, 10000, 10000, 10000, 10000, 10000]\n\
             actions = [{DEAL}, {actions}]\n"
        );
        let record = crate::Parse::parse(&text, "test").unwrap();
        let outcome = crate::Replay::replay(&record).unwrap();
        (record, outcome)
    }

    /// Button opens, big blind calls, both check the flop, big blind bets turn.
    fn worked() -> Vec<Self> {
        let (r, o) = Self::hand(
            "'p3 f', 'p4 f', 'p5 f', 'p6 cbr 225', 'p1 f', 'p2 cc', \
             'd db 7d5h9d', 'p2 cc', 'p6 cc', 'd db 2s', 'p2 cbr 250', 'p6 f'",
        );
        Self::spots(&r, &o).expect("reduces")
    }
}

#[test]
fn one_spot_per_postflop_decision() {
    let spots = Spot::worked();
    assert_eq!(spots.len(), 4);
    assert_eq!(spots.iter().map(Spot::seat).collect::<Vec<_>>(), [1, 5, 1, 5]);
    assert_eq!(
        spots.iter().map(Spot::street).collect::<Vec<_>>(),
        [Street::Flop, Street::Flop, Street::Turn, Street::Turn]
    );
}

/// The out-of-position seat acts first postflop and plays the big blind.
#[test]
fn seats_map_onto_heads_up_roles() {
    let spots = Spot::worked();
    assert_eq!(spots[0].witness().turn(), Turn::Choice(1));
    assert_eq!(spots[1].witness().turn(), Turn::Choice(0));
}

/// A flop decision must not be able to see the turn card.
#[test]
fn the_hero_sees_only_their_own_street() {
    let spots = Spot::worked();
    assert_eq!(spots[0].witness().seen().public().size(), 3);
    assert_eq!(spots[2].witness().seen().public().size(), 4);
}

#[test]
fn each_hero_sees_their_own_hole_cards() {
    let spots = Spot::worked();
    // p2 is 8s4c, p6 is 6c7s.
    assert_eq!(spots[0].witness().seen().pocket(), &Hand::try_from("8s4c").unwrap());
    assert_eq!(spots[1].witness().seen().pocket(), &Hand::try_from("6c7s").unwrap());
}

/// The engine state carries both hands even though neither witness does —
/// without it a rollout could never reach a showdown.
#[test]
fn the_game_holds_what_the_witness_hides() {
    let spots = Spot::worked();
    assert_eq!(spots[0].holes(), &[Hole::try_from("6c7s").unwrap(), Hole::try_from("8s4c").unwrap()]);
    assert_eq!(spots[0].game().turn(), spots[0].witness().turn());
    assert_eq!(spots[0].game().pot(), spots[0].pot());
}

/// The log stopped dealing when the button folded the turn, so four cards is
/// everything there is — the river is [`crate::worlds`]'s problem.
#[test]
fn the_board_is_however_far_the_log_got() {
    assert_eq!(Spot::worked()[0].board().len(), 4);
}

#[test]
fn actions_translate_into_engine_chips() {
    let spots = Spot::worked();
    assert_eq!(spots[0].played(), Action::Check);
    assert_eq!(spots[1].played(), Action::Check);
    // 250 into a 500 pot is a half-pot bet; at 1/50 scale, 5 into 10.
    assert_eq!(spots[2].pot(), 10);
    assert_eq!(spots[2].played(), Action::Raise(5));
    assert_eq!(spots[2].edge(), Edge::Raise(Odds::new(1, 2)));
    assert_eq!(spots[3].played(), Action::Fold);
}

#[test]
fn a_blind_versus_blind_hand_yields_nothing() {
    let (r, o) = Spot::hand("'p3 f', 'p4 f', 'p5 f', 'p6 f', 'p1 cc', 'p2 cc', 'd db 7d5h9d', 'p1 cc', 'p2 cc'");
    assert!(Spot::spots(&r, &o).is_none());
}

/// A log played at a depth our grid was not anchored to is not a spot we can
/// score, and saying so beats rescaling the witness and pretending.
#[test]
fn a_hand_at_the_wrong_stack_depth_is_dropped() {
    let text = "variant = 'NT'\nantes = [0, 0, 0, 0, 0, 0]\n\
                blinds_or_straddles = [50, 100, 0, 0, 0, 0]\nmin_bet = 100\n\
                starting_stacks = [20000, 20000, 20000, 20000, 20000, 20000]\n\
                actions = ['d dh p1 TcQc', 'd dh p2 8s4c', 'd dh p3 9c3d', \
                'd dh p4 Ah4h', 'd dh p5 Th5s', 'd dh p6 6c7s', \
                'p3 f', 'p4 f', 'p5 f', 'p6 cbr 225', 'p1 f', 'p2 cc', \
                'd db 7d5h9d', 'p2 cc', 'p6 cc']\n";
    let record = crate::Parse::parse(text, "deep").unwrap();
    let outcome = crate::Replay::replay(&record).unwrap();
    assert!(Spot::spots(&record, &outcome).is_none());
}
