use super::*;
use kicker::*;
use pokerkit::*;

/// A single update to the blueprint profile — final values, post-discounting
/// and accumulation.
#[derive(Debug, Clone)]
pub struct Record {
    info: NlheInfo,
    edge: Edge,
    weight: Probability,
    regret: Utility,
    payoff: Utility,
    visits: u32,
}

impl Record {
    #[must_use]
    pub fn new(info: NlheInfo, edge: Edge, weight: Probability, regret: Utility, payoff: Utility, visits: u32) -> Self {
        Self {
            info,
            edge,
            weight,
            regret,
            payoff,
            visits,
        }
    }

    #[must_use]
    pub fn info(&self) -> &NlheInfo {
        &self.info
    }

    #[must_use]
    pub fn edge(&self) -> &Edge {
        &self.edge
    }

    #[must_use]
    pub fn weight(&self) -> Probability {
        self.weight
    }

    #[must_use]
    pub fn regret(&self) -> Utility {
        self.regret
    }

    #[must_use]
    pub fn payoff(&self) -> Utility {
        self.payoff
    }

    #[must_use]
    pub fn visits(&self) -> u32 {
        self.visits
    }
}
