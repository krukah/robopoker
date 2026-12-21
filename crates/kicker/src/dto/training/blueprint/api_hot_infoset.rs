use crate::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ApiHotInfoset {
    pub past: Subgame,
    pub present: Abstraction,
    pub choices: Path,
    pub max_regret: f32,
    pub edges: i64,
}

impl ApiHotInfoset {
    #[must_use]
    pub fn past(&self) -> Subgame {
        self.past
    }

    #[must_use]
    pub fn present(&self) -> Abstraction {
        self.present
    }

    #[must_use]
    pub fn choices(&self) -> Path {
        self.choices
    }

    #[must_use]
    pub fn max_regret(&self) -> f32 {
        self.max_regret
    }

    #[must_use]
    pub fn edges(&self) -> i64 {
        self.edges
    }
}
