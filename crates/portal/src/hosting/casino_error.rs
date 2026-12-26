use pokerkit::Variant;

/// Why a [`super::Casino`] could not open, find, or bridge a room.
#[derive(Debug, thiserror::Error)]
pub enum CasinoError {
    #[error("variant {} is not a live opponent", .0.label())]
    Unspawnable(Variant),
    #[error("variant {} needs a blueprint but this Casino was started without one", .0.label())]
    Blueprint(Variant),
    #[error(transparent)]
    Database(#[from] tokio_postgres::Error),
    #[error("room not found")]
    Missing,
    #[error(transparent)]
    Closed(#[from] actix_ws::Closed),
}
