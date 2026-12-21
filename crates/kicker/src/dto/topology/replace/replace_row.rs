use crate::*;
use deuce::*;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct ReplaceRow {
    pub wrt: Abstraction,
    pub obs: Observation,
}

impl ReplaceRow {
    #[must_use]
    pub fn wrt(&self) -> Abstraction {
        self.wrt
    }

    #[must_use]
    pub fn obs(&self) -> Observation {
        self.obs
    }
}
