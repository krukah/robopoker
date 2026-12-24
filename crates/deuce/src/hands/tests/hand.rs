use super::super::hand::*;
use crate::*;
use pokerkit::Arbitrary;

#[test]
fn bijective_u64() {
    let hand = Hand::random();
    assert_eq!(hand, Hand::from(u64::from(hand)));
}

#[test]
fn card_iteration() {
    let mut iter = Hand::try_from("Jc Ts 2c Js").unwrap().into_iter();
    assert_eq!(iter.next(), Some(Card::try_from("2c").unwrap()));
    assert_eq!(iter.next(), Some(Card::try_from("Ts").unwrap()));
    assert_eq!(iter.next(), Some(Card::try_from("Jc").unwrap()));
    assert_eq!(iter.next(), Some(Card::try_from("Js").unwrap()));
    assert_eq!(iter.next(), None);
}

#[test]
fn vec_from_matches_iterator() {
    let hand = Hand::try_from("Jc Ts 2c Js").unwrap();
    let from_vec = Vec::<Card>::from(hand);
    let from_iter = hand.collect::<Vec<Card>>();
    assert_eq!(from_vec, from_iter);
}

#[test]
#[cfg(not(feature = "shortdeck"))]
fn ranks_in_suit() {
    let hand = Hand::try_from("2c 3d 4h 5s 6c 7d 8h 9s Tc Jd Qh Ks Ac").unwrap();
    assert_eq!(u16::from(hand.of(&Suit::C)), 0b000_1000100010001); // C (2c, 6c, Tc, Ac)
    assert_eq!(u16::from(hand.of(&Suit::D)), 0b000_0001000100010); // D (3d, 7d, Jd)
    assert_eq!(u16::from(hand.of(&Suit::H)), 0b000_0010001000100); // H (4h, 8h, Qh)
    assert_eq!(u16::from(hand.of(&Suit::S)), 0b000_0100010001000); // S (5s, 9s, Ks)
}
