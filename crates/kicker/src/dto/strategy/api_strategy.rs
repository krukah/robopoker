use crate::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiStrategy {
    pub history: Subgame,
    pub present: Abstraction,
    pub choices: Path,
    pub field: Field,
    pub spr: u8,
    pub accumulated: BTreeMap<Edge, f32>,
    pub visits: BTreeMap<Edge, u32>,
    pub payoff: f32,
}

impl ApiStrategy {
    #[must_use]
    pub fn history(&self) -> Subgame {
        self.history
    }

    #[must_use]
    pub fn present(&self) -> Abstraction {
        self.present
    }

    #[must_use]
    pub fn choices(&self) -> Path {
        self.choices
    }

    #[must_use]
    pub fn field(&self) -> Field {
        self.field
    }

    #[must_use]
    pub fn spr(&self) -> u8 {
        self.spr
    }

    #[must_use]
    pub fn accumulated(&self) -> &BTreeMap<Edge, f32> {
        &self.accumulated
    }

    #[must_use]
    pub fn visits(&self) -> &BTreeMap<Edge, u32> {
        &self.visits
    }

    #[must_use]
    pub fn payoff(&self) -> f32 {
        self.payoff
    }
}
