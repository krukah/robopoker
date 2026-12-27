use kicker::*;

/// Why a [`super::StrategyAPI`] request could not be answered.
#[derive(Debug, thiserror::Error)]
pub enum StrategyError {
    #[error(transparent)]
    Play(#[from] PlayError),
    #[error("strategy range endpoint requires in-memory blueprint")]
    Range,
    #[error("subgame solve requires in-memory blueprint")]
    Solve,
    #[error("subgame solve ran out of time before it reached the decision")]
    Unvisited,
    #[error("posterior endpoint requires in-memory blueprint")]
    Posterior,
    #[error("aggregate grid usage: {0}")]
    Grid(#[source] tokio_postgres::Error),
}
