use tokio_postgres::Error as PgErr;

/// Which [`super::TrainingAPI`] query failed, carrying the database cause.
#[derive(Debug, thiserror::Error)]
pub enum TrainingError {
    #[error("fetch status: {0}")]
    Status(#[source] PgErr),
    #[error("fetch snapshots: {0}")]
    Snapshots(#[source] PgErr),
    #[error("fetch blueprint stats: {0}")]
    Stats(#[source] PgErr),
    #[error("fetch street stats: {0}")]
    Streets(#[source] PgErr),
    #[error("fetch cold infosets: {0}")]
    Cold(#[source] PgErr),
    #[error("fetch hot infosets: {0}")]
    Hot(#[source] PgErr),
    #[error("fetch convergence: {0}")]
    Convergence(#[source] PgErr),
    #[error("fetch saturation: {0}")]
    Saturation(#[source] PgErr),
}
