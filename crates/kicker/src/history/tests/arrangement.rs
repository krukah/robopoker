use super::super::arrangement::*;
use deuce::*;
use pokerkit::*;

#[test]
fn shuffle() {
    let random = Arrangement::random();
    assert_eq!(random.observation(), random.shuffle().observation());
}

#[test]
fn permute() {
    let random = Arrangement::random();
    assert_eq!(random.isomorphism(), random.permute().isomorphism());
}

/// The same hand, on suits the caller still has: here, those of one relabelling and no others.
#[test]
fn permute_within_the_deck() {
    let random = Arrangement::random();
    let deck = Deck::from(Hand::from(random.permute()));
    let seated = random.permute_within(deck).expect("a free relabelling");
    assert_eq!(random.isomorphism(), seated.isomorphism());
    assert!(seated.iter().all(|card| deck.contains(&card)), "dealt a card the deck did not have");
}

/// A class nobody can be dealt is a real answer, not a panic.
#[test]
fn permute_within_nothing() {
    assert_eq!(Arrangement::random().permute_within(Deck::from(Hand::empty())), None);
}

#[test]
fn canonical_matches_isomorphism() {
    (0..1 << 10).map(|_| Arrangement::random()).for_each(|arr| {
        assert_eq!(arr.canonical().observation(), Observation::from(arr.isomorphism()));
        assert_eq!(arr.canonical().canonical(), arr.canonical());
    });
}

#[test]
fn canonical_keeps_street_order() {
    let flop = Arrangement::from(Card::parse("Ac Ks Td Jh Qh 2c").unwrap());
    let turn = Arrangement::from(Card::parse("Ac Ks Td Jh 2c Qh").unwrap());
    assert_ne!(flop.canonical(), turn.canonical());
}

#[test]
fn canonical_ignores_order_within_a_street() {
    let a = Arrangement::from(Card::parse("Ac Ks Td Jh Qh 2c").unwrap());
    let b = Arrangement::from(Card::parse("Ks Ac Qh Td Jh 2c").unwrap());
    assert_eq!(a.canonical(), b.canonical());
}

#[test]
fn canonical_ignores_suit_names() {
    let arr = Arrangement::from(Card::parse("Ac Ks Td Jh Qh 2c 7d").unwrap());
    Permutation::exhaust()
        .iter()
        .for_each(|perm| assert_eq!(arr.permute_by(perm).canonical(), arr.canonical(), "{perm}"));
}

#[test]
fn justify() {
    let random = Arrangement::random();
    assert_eq!(random, random.justify(random.street()));
}

#[test]
fn normalize_sorts_preserves_observation() {
    let arr = Arrangement::random();
    assert_eq!(arr.observation(), arr.normalize_sorts().observation());
}

#[test]
fn normalize_sorts_idempotent() {
    let arr = Arrangement::random();
    assert_eq!(arr.normalize_sorts(), arr.normalize_sorts().normalize_sorts());
}

#[test]
fn normalize_suits_preserves_isomorphism() {
    let arr = Arrangement::random();
    assert_eq!(arr.isomorphism(), arr.normalize_suits().isomorphism());
}

#[test]
fn normalize_suits_idempotent() {
    let arr = Arrangement::random();
    assert_eq!(arr.normalize_suits(), arr.normalize_suits().normalize_suits());
}

#[test]
fn normalize_suits_preserves_ranks() {
    let arr = Arrangement::random();
    let norm = arr.normalize_suits();
    let mut arr_ranks: Vec<_> = arr.iter().map(|c| c.rank()).collect();
    let mut norm_ranks: Vec<_> = norm.iter().map(|c| c.rank()).collect();
    arr_ranks.sort();
    norm_ranks.sort();
    assert_eq!(arr_ranks, norm_ranks);
}

#[test]
fn normalize_sorts_preserves_isomorphism() {
    let arr = Arrangement::random();
    assert_eq!(arr.isomorphism(), arr.normalize_sorts().isomorphism());
}

#[test]
fn same_observation_same_sorts_normalization() {
    let arr = Arrangement::random();
    let reordered = arr.shuffle();
    assert_eq!(arr.observation(), reordered.observation()); // precondition
    assert_eq!(arr.normalize_sorts(), reordered.normalize_sorts());
}

#[test]
fn same_isomorphism_same_suits_observation() {
    let arr = Arrangement::random();
    let permuted = arr.permute();
    assert_eq!(arr.isomorphism(), permuted.isomorphism()); // precondition
    assert_eq!(arr.normalize_suits().observation(), permuted.normalize_suits().observation());
}

#[test]
fn normalize_equals_composition() {
    let arr = Arrangement::random();
    assert_eq!(arr.normalize(), arr.normalize_sorts().normalize_suits().normalize_sorts());
}

/// Arrangement from Observation is deterministic: same Observation
/// always produces the same per-street card assignment.
#[test]
fn from_observation_deterministic() {
    let obs = Observation::from(Street::Rive);
    assert_eq!(Arrangement::from(obs), Arrangement::from(obs));
}

/// Round-tripping Observation → Arrangement → Observation preserves
/// the card set even though within-street order may change.
#[test]
fn observation_roundtrip_preserves_cards() {
    let arr = Arrangement::random();
    let roundtrip = Arrangement::from(arr.observation());
    assert_eq!(arr.observation(), roundtrip.observation());
}

/// Arrangement from Observation assigns cards to correct street slots:
/// first 2 = pocket, next 3 = flop, next 1 = turn, next 1 = river.
#[test]
fn from_observation_street_assignment() {
    let obs = Observation::from(Street::Rive);
    let arr = Arrangement::from(obs);
    assert_eq!(arr.pocket().len(), 2);
    assert_eq!(arr.revealed(Street::Flop).len(), 3);
    assert_eq!(arr.revealed(Street::Turn).len(), 1);
    assert_eq!(arr.revealed(Street::Rive).len(), 1);
    let all = Hand::from(arr.pocket())
        + Hand::from(arr.revealed(Street::Flop))
        + Hand::from(arr.revealed(Street::Turn))
        + Hand::from(arr.revealed(Street::Rive));
    assert_eq!(all, Hand::from(arr));
}
