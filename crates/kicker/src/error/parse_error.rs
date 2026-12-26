/// Why a kicker type failed to parse from its string form.
#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    #[error("invalid integer: {0}")]
    Int(#[from] std::num::ParseIntError),
    #[error("invalid edge format")]
    Edge,
    #[error("odds string missing + or -")]
    Odds,
    #[error("invalid state string")]
    State,
    #[error("invalid player turn")]
    Turn,
    #[error("invalid street")]
    Street,
    #[error("broken delimiter")]
    Delimiter,
    #[error("fingerprint term without '='")]
    Term,
}
