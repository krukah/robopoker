use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ApiStatus {
    pub epoch: i64,
    pub infosets: i64,
    pub exploit: Option<f32>,
    pub stamped: Option<i64>,
}

impl ApiStatus {
    #[must_use]
    pub fn epoch(&self) -> i64 {
        self.epoch
    }

    #[must_use]
    pub fn infosets(&self) -> i64 {
        self.infosets
    }

    #[must_use]
    pub fn exploit(&self) -> Option<f32> {
        self.exploit
    }

    #[must_use]
    pub fn stamped(&self) -> Option<i64> {
        self.stamped
    }
}
