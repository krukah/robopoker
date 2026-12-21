use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ApiPlayer {
    pub seat: usize,
    pub stack: i16,
    pub won: i16,
}

impl ApiPlayer {
    #[must_use]
    pub fn seat(&self) -> usize {
        self.seat
    }

    #[must_use]
    pub fn stack(&self) -> i16 {
        self.stack
    }

    #[must_use]
    pub fn won(&self) -> i16 {
        self.won
    }
}
