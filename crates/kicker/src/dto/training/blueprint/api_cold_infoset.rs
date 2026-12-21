use crate::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ApiColdInfoset {
    pub past: Subgame,
    pub present: Abstraction,
    pub choices: Path,
    pub visits: i32,
    pub edges: i64,
}

impl ApiColdInfoset {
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
    pub fn visits(&self) -> i32 {
        self.visits
    }

    #[must_use]
    pub fn edges(&self) -> i64 {
        self.edges
    }
}
