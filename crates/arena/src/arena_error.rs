use pokerkit::Position;

/// Everything that can fail while replaying or evaluating a stored hand.
#[derive(Debug, thiserror::Error)]
pub enum ArenaError {
    #[error("seat {0} not found")]
    SeatMissing(Position),
    #[error("seat {0} out of bounds for N={n}", n = pokerkit::N)]
    SeatOutOfBounds(Position),
    #[error("not enough board cards at cursor {0}")]
    BoardExhausted(usize),
    #[error(transparent)]
    Rule(#[from] kicker::RuleError),
    #[error(transparent)]
    Postgres(#[from] tokio_postgres::Error),
}
