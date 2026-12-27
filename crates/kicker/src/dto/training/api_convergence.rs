use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ApiConvergence {
    pub epoch: i64,
    pub regret: f32,
    pub delta: f32,
    pub stamped: i64,
}

impl ApiConvergence {
    pub fn epoch(&self) -> i64 {
        self.epoch
    }

    /// The regret summed over every information set.
    pub fn regret(&self) -> f32 {
        self.regret
    }

    pub fn delta(&self) -> f32 {
        self.delta
    }

    pub fn stamped(&self) -> i64 {
        self.stamped
    }
}
