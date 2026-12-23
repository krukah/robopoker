use super::super::lehmer::*;
use crate::*;

#[test]
fn identity_sorted() {
    let cards = Card::parse("2c 3d 4h").unwrap();
    assert_eq!(Lehmer::of(&cards), Lehmer::identity());
}

#[test]
fn identity_arrange() {
    let cards = Card::parse("2c 5d Th").unwrap();
    let hand = Hand::from(cards.clone());
    assert_eq!(Lehmer::identity().arrange(hand).collect::<Vec<_>>(), cards);
}

#[test]
fn round_trip_hole() {
    let cards = Card::parse("Kd 7h").unwrap();
    let hand = Hand::from(cards.clone());
    assert_eq!(Lehmer::of(&cards).arrange(hand).collect::<Vec<_>>(), cards);
}

#[test]
fn round_trip_board() {
    let cards = Card::parse("Qs 2c Ah Td 5s").unwrap();
    let hand = Hand::from(cards.clone());
    assert_eq!(Lehmer::of(&cards).arrange(hand).collect::<Vec<_>>(), cards);
}

#[test]
fn reverse_two() {
    let fwd = Card::parse("7h Kd").unwrap();
    let rev = Card::parse("Kd 7h").unwrap();
    assert_eq!(u8::from(Lehmer::of(&fwd)), 0);
    assert_eq!(u8::from(Lehmer::of(&rev)), 1);
}

#[test]
fn reverse_max() {
    let cards = Card::parse("As Qs Th 5d 2c").unwrap();
    assert_eq!(u8::from(Lehmer::of(&cards)), 119);
}

/// all n! codes produce distinct arrangements that round-trip, for every valid size
#[test]
fn bijective_all_sizes() {
    let hands = [
        Hand::empty(),
        Hand::try_from("Ac").unwrap(),
        Hand::try_from("7h Kd").unwrap(),
        Hand::try_from("2c 5d Th").unwrap(),
        Hand::try_from("Js Qh 3c Ad").unwrap(),
        Hand::try_from("2c 5d Th Qs As").unwrap(),
    ];
    for (n, hand) in hands.iter().enumerate() {
        let f = Lehmer::factorial(n);
        let mut seen = std::collections::HashSet::new();
        for code in 0..f {
            let arranged = Lehmer::from(code).arrange(*hand).collect::<Vec<_>>();
            seen.insert(arranged.clone());
            assert_eq!(u8::from(Lehmer::of(&arranged)), code);
        }
        assert_eq!(seen.len(), f as usize);
    }
}

/// identity is always code 0, reverse is always code n!-1
#[test]
fn boundary_codes() {
    let hands = [
        Hand::empty(),
        Hand::try_from("Ac").unwrap(),
        Hand::try_from("7h Kd").unwrap(),
        Hand::try_from("2c 5d Th").unwrap(),
        Hand::try_from("Js Qh 3c Ad").unwrap(),
        Hand::try_from("2c 5d Th Qs As").unwrap(),
    ];
    for (n, hand) in hands.iter().enumerate() {
        let sorted = Vec::<Card>::from(*hand);
        let reversed = sorted.iter().rev().copied().collect::<Vec<_>>();
        assert_eq!(u8::from(Lehmer::of(&sorted)), 0);
        assert_eq!(u8::from(Lehmer::of(&reversed)), Lehmer::factorial(n) - 1);
    }
}

/// identity always reproduces Hand's canonical iteration order
#[test]
fn identity_is_canonical() {
    let hands = [
        Hand::empty(),
        Hand::try_from("Ac").unwrap(),
        Hand::try_from("Kd 7h").unwrap(),
        Hand::try_from("2c 5d Th Qs As").unwrap(),
    ];
    for hand in hands {
        let canonical = Vec::<Card>::from(hand);
        let arranged = Lehmer::identity().arrange(hand).collect::<Vec<_>>();
        assert_eq!(arranged, canonical);
    }
}

/// the set of cards is preserved regardless of permutation
#[test]
fn arrange_preserves_hand() {
    let hand = Hand::try_from("3c 7d Jh Ks").unwrap();
    for code in 0..24u8 {
        let arranged = Lehmer::from(code).arrange(hand);
        assert_eq!(arranged.collect::<Hand>(), hand);
    }
}

/// trivial sizes: empty and singleton always produce identity
#[test]
fn degenerate_sizes() {
    assert_eq!(Lehmer::of(&[]), Lehmer::identity());
    let card = Card::try_from("Ah").unwrap();
    assert_eq!(Lehmer::of(&[card]), Lehmer::identity());
    assert_eq!(Lehmer::from(0).arrange(Hand::from(card)).collect::<Vec<_>>(), vec![card]);
}

/// `FromIterator`<Card> agrees with `Lehmer::of`
#[test]
fn from_iterator() {
    let cards = Card::parse("Qs 2c Ah Td 5s").unwrap();
    let collected = cards.iter().copied().collect::<Lehmer>();
    assert_eq!(collected, Lehmer::of(&cards));
}
