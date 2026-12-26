use crate::strategy::StrategyError;
use crate::training::TrainingError;

/// Why a [`super::Backend`] could not answer a litmus lookup.
#[derive(Debug, thiserror::Error)]
pub enum BackendError {
    #[error(transparent)]
    Strategy(#[from] StrategyError),
    #[error(transparent)]
    Training(#[from] TrainingError),
}
