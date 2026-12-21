use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ApiConvergence {
    pub epoch: i64,
    pub exploit: f32,
    pub delta: f32,
    pub stamped: i64,
}

impl ApiConvergence {
    #[must_use]
    pub fn epoch(&self) -> i64 {
        self.epoch
    }

    #[must_use]
    pub fn exploit(&self) -> f32 {
        self.exploit
    }

    #[must_use]
    pub fn delta(&self) -> f32 {
        self.delta
    }

    #[must_use]
    pub fn stamped(&self) -> i64 {
        self.stamped
    }
}
