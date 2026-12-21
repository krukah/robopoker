use crate::*;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct ReplaceAbs {
    pub wrt: Abstraction,
}

impl ReplaceAbs {
    #[must_use]
    pub fn wrt(&self) -> Abstraction {
        self.wrt
    }
}
