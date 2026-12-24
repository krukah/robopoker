use super::super::board::*;
use crate::*;

#[test]
fn empty_board() {
    let board = Board::empty();
    assert_eq!(board.cards().count(), 0);
    assert_eq!(board.perm(), Lehmer::identity());
}

#[test]
fn deal_preserves_order() {
    let mut board = Board::empty();
    board.deal(&Card::parse("Qh 5d Td").unwrap());
    assert_eq!(board.to_string(), "Qh 5d Td");
}

#[test]
fn deal_incremental() {
    let mut board = Board::empty();
    board.deal(&Card::parse("Qh 5d Td").unwrap());
    board.deal(&Card::parse("Ah").unwrap());
    board.deal(&Card::parse("2c").unwrap());
    assert_eq!(board.to_string(), "Qh 5d Td Ah 2c");
    assert_eq!(board.street(), Street::Rive);
}

#[test]
fn upto_keeps_deal_order() {
    let board = Board::from(Card::parse("Qh 5d Td Ah 2c").unwrap().as_slice());
    assert_eq!(board.upto(Street::Flop).to_string(), "Qh 5d Td");
    assert_eq!(board.upto(Street::Turn).to_string(), "Qh 5d Td Ah");
    assert_eq!(board.upto(Street::Pref).to_string(), "");
}

#[test]
fn upto_a_street_not_reached_is_the_board_itself() {
    let board = Board::from(Card::parse("Qh 5d Td").unwrap().as_slice());
    assert_eq!(board.upto(Street::Rive), board);
}

#[test]
fn undeal_takes_back_one_street() {
    let board = Board::from(Card::parse("Qh 5d Td Ah 2c").unwrap().as_slice());
    assert_eq!(board.undeal().to_string(), "Qh 5d Td Ah");
    assert_eq!(board.undeal().undeal().to_string(), "Qh 5d Td");
    assert_eq!(board.undeal().undeal().undeal(), Board::empty());
}

#[test]
fn a_board_extends_its_own_prefixes() {
    let board = Board::from(Card::parse("Qh 5d Td Ah 2c").unwrap().as_slice());
    assert!(board.extends(&board));
    assert!(board.extends(&board.undeal()));
    assert!(board.extends(&Board::empty()));
    assert!(!board.undeal().extends(&board));
}

#[test]
fn a_board_does_not_extend_a_different_run() {
    let board = Board::from(Card::parse("Qh 5d Td Ah").unwrap().as_slice());
    let other = Board::from(Card::parse("Qh 5d 2s").unwrap().as_slice());
    assert!(!board.extends(&other));
}

#[test]
fn hand_round_trip() {
    let hand = Hand::try_from("Qh 5d Td Ah 2c").unwrap();
    let board = Board::from(hand);
    assert_eq!(Hand::from(board), hand);
}
