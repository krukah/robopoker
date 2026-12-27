use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ApiStatus {
    pub epoch: i64,
    pub infosets: i64,
    pub regret: Option<f32>,
    pub stamped: Option<i64>,
}

impl ApiStatus {
    pub fn epoch(&self) -> i64 {
        self.epoch
    }

    pub fn infosets(&self) -> i64 {
        self.infosets
    }

    /// The regret summed over every information set.
    pub fn regret(&self) -> Option<f32> {
        self.regret
    }

    pub fn stamped(&self) -> Option<i64> {
        self.stamped
    }
}
