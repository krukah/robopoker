use super::super::observation_seq::*;
use crate::*;

#[test]
fn deref_delegates() {
    let obs = Observation::try_from("AcKs~QhJhTd").unwrap();
    let seq = ObservationSeq::from(obs);
    assert_eq!(seq.pocket(), obs.pocket());
    assert_eq!(seq.public(), obs.public());
    assert_eq!(seq.street(), obs.street());
}

#[test]
fn identity_board_is_canonical() {
    let obs = Observation::try_from("AcKs~QhJhTd").unwrap();
    let seq = ObservationSeq::from(obs);
    assert_eq!(seq.board().cards().collect::<Vec<_>>(), Vec::<Card>::from(*obs.public()));
}

#[test]
fn from_ordered_board() {
    let hole = Hole::try_from("AcKs").unwrap();
    let board = Card::parse("Td Jh Qh").unwrap();
    let seq = ObservationSeq::from((hole, board.as_slice()));
    assert_eq!(seq.board().cards().collect::<Vec<_>>(), board);
    assert_eq!(seq.street(), Street::Flop);
}

#[test]
fn round_trip_observation() {
    let obs = Observation::try_from("AcKs~QhJhTd").unwrap();
    let perm = Lehmer::from(3u8);
    let seq = ObservationSeq::from((obs, perm));
    assert_eq!(Observation::from(seq), obs);
    assert_eq!(seq.perm(), perm);
}

#[test]
fn board_preserves_hand() {
    let hole = Hole::try_from("7h2c").unwrap();
    let board = Card::parse("Qs As Td Jh 5d").unwrap();
    let seq = ObservationSeq::from((hole, board.as_slice()));
    assert_eq!(Hand::from(seq.board()), *seq.public());
}

#[test]
fn preflop_empty_board() {
    let obs = Observation::try_from("AcKs").unwrap();
    let seq = ObservationSeq::from(obs);
    assert_eq!(seq.board().size(), 0);
    assert_eq!(seq.perm(), Lehmer::identity());
}
