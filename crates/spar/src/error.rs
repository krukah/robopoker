use kicker::*;

/// Why a hand against Slumbot could not be played to completion.
#[derive(Debug, thiserror::Error)]
pub enum SparError {
    #[error("http: {0}")]
    Http(#[from] reqwest::Error),
    #[error("decode: {0}")]
    Decode(#[from] serde_json::Error),
    #[error("act before any token was minted")]
    Tokenless,
    #[error("invalid amount: {0}")]
    Int(#[from] std::num::ParseIntError),
    #[error("bad card")]
    Card,
    #[error("expected 2 hole cards, got {0}")]
    Hole(usize),
    #[error("empty action token")]
    Empty,
    #[error("b without amount")]
    Amount,
    #[error("unknown action char '{0}'")]
    Glyph(char),
    #[error("slumbot left us at {0:?} with no winnings")]
    Stalled(Turn),
    #[error("slumbot's turn but no action received")]
    Silent,
    #[error(transparent)]
    Play(#[from] PlayError),
}
