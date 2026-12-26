/// Why a [`super::GameplayAPI`] hand query failed.
#[derive(Debug, thiserror::Error)]
pub enum GameplayError {
    #[error(transparent)]
    Database(#[from] tokio_postgres::Error),
    #[error(transparent)]
    Replay(#[from] arena::ArenaError),
}
