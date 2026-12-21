use crate::*;

/// Text that does not parse as cards, or cards that do not form the requested
/// hand (a hole, an observation).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CardError {
    // lint:allow(stringly-error, type-comment) the raw text that failed to parse as a rank
    #[error("invalid rank `{0}`")]
    Rank(String),
    // lint:allow(stringly-error, type-comment) the raw text that failed to parse as a suit
    #[error("invalid suit `{0}`")]
    Suit(String),
    // lint:allow(stringly-error, type-comment) the raw text that failed to parse as a card
    #[error("invalid card `{0}`: expected a rank then a suit")]
    Card(String),
    #[error("{0} cards is not a hole plus a flop, turn, or river board")]
    Count(usize),
    #[error("{0} cards contain a duplicate")]
    Duplicate(usize),
    #[error("pocket {pocket} shares cards with board {public}")]
    Overlap { pocket: Hand, public: Hand },
    #[error("pocket {pocket} and board {public} are not a hole plus a flop, turn, or river")]
    Counts { pocket: Hand, public: Hand },
    #[error("hole {0} is not exactly two cards")]
    Hole(Hand),
}
