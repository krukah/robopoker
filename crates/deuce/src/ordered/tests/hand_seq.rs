use super::super::hand_seq::*;
use crate::*;

#[test]
fn empty() {
    let seq = HandSeq::empty();
    assert_eq!(seq.size(), 0);
    assert_eq!(seq.into_iter().count(), 0);
}

#[test]
fn from_hand_is_canonical() {
    let hand = Hand::try_from("Qh 5d Td").unwrap();
    let seq = HandSeq::from(hand);
    assert_eq!(seq.into_iter().collect::<Vec<_>>(), Vec::<Card>::from(hand));
}

#[test]
fn collect_preserves_order() {
    let cards = Card::parse("Qh 5d Td").unwrap();
    let seq = cards.iter().copied().collect::<HandSeq>();
    assert_eq!(seq.into_iter().collect::<Vec<_>>(), cards);
}

#[test]
fn deal_preserves_order() {
    let mut seq = HandSeq::empty();
    let flop = Card::parse("Qh 5d Td").unwrap();
    seq.deal(&flop);
    assert_eq!(seq.into_iter().collect::<Vec<_>>(), flop);
}

#[test]
fn deal_incremental() {
    let mut seq = HandSeq::empty();
    seq.deal(&Card::parse("Qh 5d Td").unwrap());
    seq.deal(&Card::parse("Ah").unwrap());
    seq.deal(&Card::parse("2c").unwrap());
    let expected = Card::parse("Qh 5d Td Ah 2c").unwrap();
    assert_eq!(seq.into_iter().collect::<Vec<_>>(), expected);
}

#[test]
fn add_uses_canonical_order() {
    let mut seq = HandSeq::empty();
    seq.add(Hand::try_from("Qh 5d Td").unwrap());
    let canonical = Vec::<Card>::from(Hand::try_from("Qh 5d Td").unwrap());
    assert_eq!(seq.into_iter().collect::<Vec<_>>(), canonical);
}

#[test]
fn into_hand_drops_order() {
    let cards = Card::parse("Qh 5d Td").unwrap();
    let seq = cards.iter().copied().collect::<HandSeq>();
    let hand = Hand::from(seq);
    assert_eq!(hand, Hand::try_from("Qh 5d Td").unwrap());
}

#[test]
fn clear_resets() {
    let mut seq = Card::parse("Qh 5d Td").unwrap().into_iter().collect::<HandSeq>();
    seq.clear();
    assert_eq!(seq.size(), 0);
    assert_eq!(seq.perm(), Lehmer::identity());
}

#[test]
fn ref_into_iter() {
    let seq = Card::parse("Td Qh 5d").unwrap().into_iter().collect::<HandSeq>();
    let first = (&seq).into_iter().collect::<Vec<_>>();
    let second = (&seq).into_iter().collect::<Vec<_>>();
    assert_eq!(first, second);
}
