use deuce::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApiRangeEntry {
    pub obs: Observation,
    pub weight: f32,
}

impl ApiRangeEntry {
    #[must_use]
    pub fn obs(&self) -> Observation {
        self.obs
    }

    #[must_use]
    pub fn weight(&self) -> f32 {
        self.weight
    }
}
