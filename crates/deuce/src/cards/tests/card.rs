use super::super::card::*;
use crate::*;

#[test]
fn bijective_rank_suit() {
    let card = Deck::new().draw(&mut rand::rng());
    let suit = card.suit();
    let rank = card.rank();
    assert_eq!(card, Card::from((rank, suit)));
}

#[test]
fn bijective_u8() {
    let card = Deck::new().draw(&mut rand::rng());
    assert_eq!(card, Card::from(u8::from(card)));
}

#[test]
fn bijective_u32() {
    let card = Deck::new().draw(&mut rand::rng());
    assert_eq!(card, Card::from(u32::from(card)));
}
