use super::super::replay::*;
use crate::*;
use deuce::*;

impl Replay {
    fn record(actions: &str, finishing: &str) -> Record {
        let text = format!(
            "variant = 'NT'\nantes = [0, 0, 0, 0, 0, 0]\n\
             blinds_or_straddles = [50, 100, 0, 0, 0, 0]\nmin_bet = 100\n\
             starting_stacks = [10000, 10000, 10000, 10000, 10000, 10000]\n\
             actions = [{actions}]\nfinishing_stacks = [{finishing}]\n"
        );
        crate::Parse::parse(&text, "test").unwrap()
    }
}

const DEAL: &str = "'d dh p1 TcQc', 'd dh p2 8s4c', 'd dh p3 9c3d', \
                    'd dh p4 Ah4h', 'd dh p5 Th5s', 'd dh p6 6c7s'";

#[test]
fn folds_around_award_the_blinds() {
    let r = Replay::record(
        &format!("{DEAL}, 'p3 f', 'p4 f', 'p5 f', 'p6 f', 'p1 f'"),
        "9950, 10050, 10000, 10000, 10000, 10000",
    );
    let outcome = Replay::replay(&r).unwrap();
    assert!(outcome.agrees_with(&r));
    assert!(!outcome.showdown());
    assert!(outcome.flopped().is_empty());
}

#[test]
fn river_bet_takes_it_down() {
    let r = Replay::record(
        &format!(
            "{DEAL}, 'p3 f', 'p4 cbr 210', 'p5 f', 'p6 f', 'p1 cc', 'p2 f', \
             'd db 7d5h9d', 'p1 cc', 'p4 cc', 'd db 7c', 'p1 cc', 'p4 cc', \
             'd db Qh', 'p1 cbr 230', 'p4 f'"
        ),
        "10310, 9900, 10000, 9790, 10000, 10000",
    );
    let outcome = Replay::replay(&r).unwrap();
    assert!(outcome.agrees_with(&r));
    assert_eq!(outcome.flopped(), [0, 3]);
    assert_eq!(outcome.board().len(), 5);
}

#[test]
fn nodes_use_the_engines_sizing_convention() {
    let r = Replay::record(
        &format!("{DEAL}, 'p3 f', 'p4 cbr 210', 'p5 f', 'p6 f', 'p1 f', 'p2 f'"),
        "9950, 9900, 10000, 10150, 10000, 10000",
    );
    let outcome = Replay::replay(&r).unwrap();
    let open = outcome.nodes().iter().find(|n| n.seat() == 3).unwrap();
    assert_eq!(open.street(), Street::Pref);
    assert_eq!(open.depth(), 0);
    assert_eq!(open.pot(), 150);
    assert_eq!(open.put(), 210);
    assert_eq!(open.bb_units(100), 2.1);
    assert!(!open.is_shove());
    assert!(outcome.agrees_with(&r));
}

#[test]
fn turn_order_accepts_a_well_formed_log() {
    let r = Replay::record(
        &format!("{DEAL}, 'p3 f', 'p4 cbr 210', 'p5 f', 'p6 f', 'p1 cc', 'p2 f', 'd db 7d5h9d', 'p1 cc', 'p4 cc'"),
        "9790, 9900, 10000, 9790, 10000, 10000",
    );
    assert_eq!(Replay::turn_order(&r), None);
}

#[test]
fn turn_order_catches_a_skipped_seat() {
    let r = Replay::record(&format!("{DEAL}, 'p4 f'"), "9950, 9900, 10000, 10000, 10000, 10000");
    assert_eq!(Replay::turn_order(&r), Some(0));
}
