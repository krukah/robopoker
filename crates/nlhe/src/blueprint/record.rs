use super::*;
use kicker::*;
use mccfr::units::Accrual;
use mccfr::units::Mass;
use pokerkit::*;

/// A single update to the blueprint profile — final values, post-discounting
/// and accumulation.
#[derive(Debug, Clone)]
pub struct Record {
    info: NlheInfo,
    edge: Edge,
    weight: Mass,
    regret: Accrual,
    payoff: Utility,
    visits: u64,
}

impl Record {
    pub fn new(info: NlheInfo, edge: Edge, weight: Mass, regret: Accrual, payoff: Utility, visits: u64) -> Self {
        Self {
            info,
            edge,
            weight,
            regret,
            payoff,
            visits,
        }
    }

    pub fn info(&self) -> &NlheInfo {
        &self.info
    }

    pub fn edge(&self) -> &Edge {
        &self.edge
    }

    pub fn weight(&self) -> Mass {
        self.weight
    }

    pub fn regret(&self) -> Accrual {
        self.regret
    }

    pub fn payoff(&self) -> Utility {
        self.payoff
    }

    pub fn visits(&self) -> u64 {
        self.visits
    }
}
