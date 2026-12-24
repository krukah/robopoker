use super::super::parse::*;
use crate::*;
use deuce::*;

const SAMPLE: &str = r"
variant = 'NT'
ante_trimming_status = true
antes = [0, 0, 0, 0, 0, 0]
blinds_or_straddles = [50, 100, 0, 0, 0, 0]
min_bet = 100
starting_stacks = [10000, 10000, 10000, 10000, 10000, 10000]
actions = ['d dh p1 TcQc', 'd dh p2 8s4c', 'd dh p3 9c3d', 'd dh p4 Ah4h', 'd dh p5 Th5s', 'd dh p6 6c7s', 'p3 f', 'p4 cbr 210', 'p5 f', 'p6 f', 'p1 cc', 'p2 f', 'd db 7d5h9d', 'p1 cc', 'p4 cc', 'd db 7c', 'p1 cc', 'p4 cc', 'd db Qh', 'p1 cbr 230', 'p4 f']
hand = 0
players = ['MrBlue', 'MrBlonde', 'MrWhite', 'MrPink', 'MrBrown', 'Pluribus']
finishing_stacks = [10310, 9900, 10000, 9790, 10000, 10000]
";

#[test]
fn parses_a_pluribus_hand() {
    let record = Parse::parse(SAMPLE, "sample").unwrap();
    assert_eq!(record.variant(), "NT");
    assert_eq!(record.n(), 6);
    assert_eq!(record.hand(), Some(0));
    assert_eq!(record.blinds(), [50, 100, 0, 0, 0, 0]);
    assert_eq!(record.seat_of("Pluribus"), Some(5));
    assert_eq!(record.board().len(), 5);
    assert_eq!(record.holes().iter().filter(|h| h.is_some()).count(), 6);
}

#[test]
fn typed_steps_round_trip() {
    let record = Parse::parse(SAMPLE, "sample").unwrap();
    assert_eq!(record.actions()[0], Step::Deal(0, Hole::try_from("TcQc").unwrap()));
    assert_eq!(record.actions()[6], Step::Fold(2));
    assert_eq!(record.actions()[7], Step::BetTo(3, 210));
    assert_eq!(record.actions()[10], Step::CheckCall(0));
}

#[test]
fn seats_are_one_indexed_and_bounded() {
    assert_eq!(Parse::seat("p1", 6).unwrap(), 0);
    assert_eq!(Parse::seat("p6", 6).unwrap(), 5);
    assert!(Parse::seat("p7", 6).is_err());
    assert!(Parse::seat("x1", 6).is_err());
}
