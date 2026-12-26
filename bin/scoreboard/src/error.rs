/// Why the scoreboard could not be printed.
#[derive(Debug, thiserror::Error)]
pub enum ScoreboardError {
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("stdout: {0}")]
    Io(#[from] std::io::Error),
}
