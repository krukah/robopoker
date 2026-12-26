//! Concrete `litmus::Ops` impl wrapping `StrategyAPI` and `TrainingAPI`.

use super::BackendError;
use crate::strategy::StrategyAPI;
use crate::training::TrainingAPI;
use kicker::{ApiGridUsage, ApiStatus, ApiStrategy, Witness};

pub struct Backend {
    strategy: StrategyAPI,
    training: TrainingAPI,
}

impl Backend {
    pub fn new(strategy: StrategyAPI, training: TrainingAPI) -> Self {
        Self { strategy, training }
    }

    fn strategy(&self) -> &StrategyAPI {
        &self.strategy
    }

    fn training(&self) -> &TrainingAPI {
        &self.training
    }
}

#[async_trait::async_trait]
impl litmus::Ops for Backend {
    type Error = BackendError;

    async fn policy(&self, recall: Witness) -> Result<Option<ApiStrategy>, BackendError> {
        Ok(self.strategy().policy(recall).await?)
    }

    async fn grid_usage(&self) -> Result<Vec<ApiGridUsage>, BackendError> {
        Ok(self.strategy().grid_usage().await?)
    }

    async fn status(&self) -> Result<ApiStatus, BackendError> {
        Ok(self.training().status().await?)
    }
}
