use pokerkit::Bot;

/// Why a [`super::Casino`] could not open, find, or bridge a room.
#[derive(Debug, thiserror::Error)]
pub enum CasinoError {
    #[error("{0} plays from a blueprint, and this server was started without one")]
    Blueprint(Bot),
    #[error(transparent)]
    Database(#[from] tokio_postgres::Error),
    #[error("room not found")]
    Missing,
    #[error(transparent)]
    Closed(#[from] actix_ws::Closed),
}
