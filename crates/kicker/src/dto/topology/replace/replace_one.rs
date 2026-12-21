use crate::*;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct ReplaceOne {
    pub wrt: Abstraction,
    pub abs: Abstraction,
}

impl ReplaceOne {
    #[must_use]
    pub fn wrt(&self) -> Abstraction {
        self.wrt
    }

    #[must_use]
    pub fn abs(&self) -> Abstraction {
        self.abs
    }
}
