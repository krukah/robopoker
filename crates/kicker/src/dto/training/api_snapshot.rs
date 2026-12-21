use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ApiSnapshot {
    pub epoch: i64,
    pub infos: i64,
    pub nodes: i64,
    pub exploit: Option<f32>,
    pub elapsed: i64,
    pub stamped: i64,
}

impl ApiSnapshot {
    #[must_use]
    pub fn epoch(&self) -> i64 {
        self.epoch
    }

    #[must_use]
    pub fn infos(&self) -> i64 {
        self.infos
    }

    #[must_use]
    pub fn nodes(&self) -> i64 {
        self.nodes
    }

    #[must_use]
    pub fn exploit(&self) -> Option<f32> {
        self.exploit
    }

    #[must_use]
    pub fn elapsed(&self) -> i64 {
        self.elapsed
    }

    #[must_use]
    pub fn stamped(&self) -> i64 {
        self.stamped
    }
}
