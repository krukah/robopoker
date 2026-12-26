use crate::*;

/// A mutable deck of cards supporting random draws.
///
/// Wraps a [`Hand`] representing the remaining cards, with methods for
/// randomly drawing cards and dealing hands. Used for Monte Carlo sampling
/// and game simulation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Deck(Hand);

impl Default for Deck {
    fn default() -> Self {
        Self::new()
    }
}

impl Deck {
    /// Creates a fresh 52-card deck (or 36 for short deck).
    pub fn new() -> Self {
        Self(Hand::from(Hand::mask()))
    }

    /// Tests whether a card is still in the deck.
    pub fn contains(&self, card: &Card) -> bool {
        self.0.contains(card)
    }

    /// Draws and removes a uniformly random card from the deck.
    ///
    /// Unlike `Hand::next()` which is deterministic, this samples uniformly for Monte Carlo
    /// simulation.
    ///
    /// The `rng` is explicit on purpose.
    pub fn draw<R>(&mut self, rng: &mut R) -> Card
    where
        R: rand::Rng + ?Sized,
    {
        debug_assert!(self.0.size() > 0);
        let card = Card::from(
            (0..rng.random_range(0..self.0.size()))
                .fold(u64::from(self.0), |deck, _| deck & (deck - 1))
                .trailing_zeros() as u8,
        );
        self.0.remove(card);
        card
    }

    /// Deals the appropriate number of cards for the next street.
    pub fn deal<R>(&mut self, street: Street, rng: &mut R) -> Hand
    where
        R: rand::Rng + ?Sized,
    {
        (0..street.next().n_revealed())
            .map(|_| self.draw(rng))
            .map(Hand::from)
            .fold(Hand::empty(), Hand::add)
    }

    /// Deals two cards as a player's hole cards.
    pub fn hole<R>(&mut self, rng: &mut R) -> Hole
    where
        R: rand::Rng + ?Sized,
    {
        let a = self.draw(rng);
        let b = self.draw(rng);
        Hole::from((a, b))
    }
}

impl From<Deck> for Hand {
    fn from(deck: Deck) -> Self {
        deck.0
    }
}

impl From<Hand> for Deck {
    fn from(hand: Hand) -> Self {
        Self(hand)
    }
}

#[allow(clippy::copy_iterator, reason = "Deck is a u64 bitset; a copy is an independent deck by design")]
impl Iterator for Deck {
    type Item = Card;

    fn next(&mut self) -> Option<Self::Item> {
        Some(self.draw(&mut rand::rng()))
    }
}
