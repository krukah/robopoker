use crate::Route;
use kicker::Turn;

/// Everything that can fail while playing a hand against Slumbot.
#[derive(Debug, thiserror::Error)]
pub enum SparError {
    #[error(transparent)]
    Http(#[from] reqwest::Error),
    // lint:allow(stringly-error, type-comment) Slumbot's raw response body, which failed to decode as JSON
    #[error("{route} decode: {source}\nbody: {body}")]
    Decode {
        route: Route,
        body: String,
        source: serde_json::Error,
    },
    #[error("no token")]
    NoToken,
    #[error("empty action token")]
    EmptyToken,
    #[error("b without amount")]
    MissingAmount,
    #[error(transparent)]
    Amount(#[from] std::num::ParseIntError),
    #[error("unknown action char '{0}'")]
    UnknownAction(char),
    #[error("bad card: {0}")]
    Card(#[from] deuce::CardError),
    #[error("expected 2 hole cards, got {0}")]
    HoleCount(usize),
    #[error("slumbot left us at {0:?} with no winnings")]
    Stalled(Turn),
    #[error("slumbot's turn but no action received")]
    OutOfTurn,
    #[error(transparent)]
    Rule(#[from] kicker::RuleError),
}
