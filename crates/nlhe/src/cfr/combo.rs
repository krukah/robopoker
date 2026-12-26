use deuce::Observation;
use kicker::Edge;
use pokerkit::Probability;
use std::collections::BTreeMap;

/// One private holding on a board, and how a blueprint plays it.
#[derive(Debug, Clone)]
pub struct Combo {
    observation: Observation,
    policy: BTreeMap<Edge, Probability>,
}

impl Combo {
    pub fn new(observation: Observation, policy: BTreeMap<Edge, Probability>) -> Self {
        Self { observation, policy }
    }

    pub fn observation(&self) -> Observation {
        self.observation
    }

    pub fn into_policy(self) -> BTreeMap<Edge, Probability> {
        self.policy
    }
}
