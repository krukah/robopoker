use super::super::deck::*;
use crate::*;
use rand::SeedableRng;
use std::collections::HashMap;
use std::collections::HashSet;

/// Every card must be reachable from a fresh deck, and reachable equally often.
#[test]
fn draw_is_uniform_over_a_full_deck() {
    const TRIALS: u32 = 52 * 4096;
    let ref mut rng = rand::rngs::StdRng::seed_from_u64(0xDEC4);
    let mut hist = [0u32; 52];
    for _ in 0..TRIALS {
        hist[usize::from(u8::from(Deck::new().draw(rng)))] += 1;
    }
    for (i, &count) in hist.iter().enumerate() {
        let ratio = f64::from(count) / (f64::from(TRIALS) / 52.0);
        assert!(0.85 < ratio && ratio < 1.15, "{} drawn {count} times (ratio {ratio:.3})", Card::from(i as u8));
    }
}

/// Draining a deck must yield each card exactly once — no repeat from a
/// double-counted low bit, no card stranded at the top.
#[test]
fn draining_yields_every_card_once() {
    let ref mut rng = rand::rngs::StdRng::seed_from_u64(0xDEC5);
    let mut deck = Deck::new();
    assert_eq!(52, (0..52).map(|_| deck.draw(rng)).collect::<HashSet<_>>().len());
    assert_eq!(0, Hand::from(deck).size());
}

/// A depleted deck is still uniform over what remains, including its own
/// highest card.
#[test]
fn draw_is_uniform_over_a_depleted_deck() {
    let ref mut rng = rand::rngs::StdRng::seed_from_u64(0xDEC6);
    let hand = Hand::from(Card::parse("2c 7d Th As").unwrap());
    let mut hist = HashMap::new();
    for _ in 0..4096 {
        *hist.entry(Deck::from(hand).draw(rng)).or_insert(0usize) += 1;
    }
    assert_eq!(4, hist.len());
    for (card, count) in hist {
        assert!(768 < count && count < 1280, "{card} drawn {count} times");
    }
}
