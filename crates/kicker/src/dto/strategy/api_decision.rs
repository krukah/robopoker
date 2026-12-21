use crate::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ApiDecision {
    pub edge: Edge,
    pub mass: f32,
}

impl ApiDecision {
    #[must_use]
    pub fn edge(&self) -> Edge {
        self.edge
    }

    #[must_use]
    pub fn mass(&self) -> f32 {
        self.mass
    }
}
