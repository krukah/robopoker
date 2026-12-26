use kicker::PlayError;
use pokerkit::Position;

/// Why a stored hand cannot be replayed or scored.
#[derive(Debug, thiserror::Error)]
pub enum ArenaError {
    #[error("seat {0} not found")]
    Seat(Position),
    #[error("seat {0} out of bounds for N={n}", n = pokerkit::N)]
    Bounds(Position),
    #[error("not enough board cards at cursor {0}")]
    Board(usize),
    #[error(transparent)]
    Play(#[from] PlayError),
    #[error(transparent)]
    Database(#[from] tokio_postgres::Error),
}
