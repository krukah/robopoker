use super::super::permutation::*;
use crate::*;

#[test]
fn map_identity() {
    let identity = Permutation::identity();
    assert_eq!(identity.map(&Suit::C), Suit::C);
    assert_eq!(identity.map(&Suit::D), Suit::D);
    assert_eq!(identity.map(&Suit::H), Suit::H);
    assert_eq!(identity.map(&Suit::S), Suit::S);
}

#[test]
fn map_arbitrary() {
    let permutation = Permutation([Suit::H, Suit::S, Suit::C, Suit::D]);
    assert_eq!(permutation.map(&Suit::C), Suit::H);
    assert_eq!(permutation.map(&Suit::D), Suit::S);
    assert_eq!(permutation.map(&Suit::H), Suit::C);
    assert_eq!(permutation.map(&Suit::S), Suit::D);
}

#[test]
fn permute_simple() {
    let permutation = Permutation([Suit::H, Suit::C, Suit::S, Suit::D]);
    let hearts = Hand::from(0b_0100_0100_0100_0100_0100_0100_0100_0100_u64);
    let spades = Hand::from(0b_1000_1000_1000_1000_1000_1000_1000_1000_u64);
    assert_eq!(permutation.image(&hearts), spades);
}

#[test]
fn permute_unique() {
    let ref hand = Hand::try_from("Ac Kd Qh Js").unwrap();
    let mut unique = std::collections::HashSet::new();
    let n = Permutation::exhaust()
        .into_iter()
        .map(|p| p.image(hand))
        .inspect(|h| assert!(unique.insert(*h)))
        .count();
    assert_eq!(n, 24);
}

#[test]
fn permute_complex() {
    let permutation = Permutation([Suit::D, Suit::H, Suit::C, Suit::S]);
    let original = Hand::from(0b_1010_1010_1010_1010__0100_0100_0100_0100_u64);
    let permuted = Hand::from(0b_1100_1100_1100_1100__0001_0001_0001_0001_u64);
    assert_eq!(permutation.image(&original), permuted);
}

#[test]
fn permute_rotation() {
    let permutation = Permutation([Suit::S, Suit::C, Suit::D, Suit::H]);
    let original = Hand::try_from("Ac Kd Qh Js").unwrap();
    let permuted = Hand::try_from("As Kc Qd Jh").unwrap();
    assert_eq!(permutation.image(&original), permuted);
}

#[test]
#[cfg(not(feature = "shortdeck"))]
fn permute_interior() {
    let permutation = Permutation([Suit::C, Suit::H, Suit::D, Suit::S]);
    let original = Hand::try_from("2c 3d 4h 5s").unwrap();
    let permuted = Hand::try_from("2c 3h 4d 5s").unwrap();
    assert_eq!(permutation.image(&original), permuted);
}

#[test]
fn permute_identity() {
    use pokerkit::Arbitrary;
    let permutation = Permutation::identity();
    let hand = Hand::random();
    assert_eq!(permutation.image(&hand), hand);
}

#[test]
fn inverse_identity() {
    let identity = Permutation::identity();
    assert_eq!(identity.inverse(), identity);
}

#[test]
fn inverse_round_trip() {
    for perm in Permutation::exhaust() {
        for suit in Suit::all() {
            let mapped = perm.map(&suit);
            let recovered = perm.inverse().map(&mapped);
            assert_eq!(recovered, suit, "p(s)=t implies p^-1(t)=s");
        }
    }
}

#[test]
fn inverse_involution() {
    for perm in Permutation::exhaust() {
        assert_eq!(perm.inverse().inverse(), perm, "(p^-1)^-1 = p");
    }
}
