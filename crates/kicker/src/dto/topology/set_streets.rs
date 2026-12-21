use deuce::*;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct SetStreets {
    pub street: Street,
}

impl SetStreets {
    #[must_use]
    pub fn street(&self) -> Street {
        self.street
    }
}
