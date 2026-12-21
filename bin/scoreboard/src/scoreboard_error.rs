/// Why a scoreboard run stopped.
#[derive(Debug, thiserror::Error)]
pub(crate) enum ScoreboardError {
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}
