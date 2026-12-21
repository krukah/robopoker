use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct GetDistance {
    pub a: String,
    pub b: String,
}

impl GetDistance {
    #[must_use]
    pub fn a(&self) -> &str {
        &self.a
    }

    #[must_use]
    pub fn b(&self) -> &str {
        &self.b
    }
}
