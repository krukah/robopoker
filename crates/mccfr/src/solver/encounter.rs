use crate::CfrEdge;
use crate::units::*;

/// Accumulated CFR data for one info-action pair: strategy `weight` (normalize
/// to get policy), counterfactual `regret`, `payoff`, and `visits`.
///
/// `payoff` is the infoset-level V(I), stored redundantly on every action so
/// frontier evaluation in depth-limited search and subgame solving is a single
/// lookup.
#[derive(Debug, Clone, Copy, Default)]
pub struct Encounter {
    weight: Mass,
    regret: Accrual,
    payoff: Utility,
    visits: u64,
}

impl Encounter {
    pub fn weight_mut(&mut self) -> &mut Mass {
        &mut self.weight
    }

    pub fn regret_mut(&mut self) -> &mut Accrual {
        &mut self.regret
    }

    pub fn payoff_mut(&mut self) -> &mut Utility {
        &mut self.payoff
    }

    pub fn visits_mut(&mut self) -> &mut u64 {
        &mut self.visits
    }

    pub fn new(weight: Mass, regret: Accrual, payoff: Utility, visits: u64) -> Self {
        Self {
            weight,
            regret,
            payoff,
            visits,
        }
    }
}

impl<E> From<&E> for Encounter
where
    E: CfrEdge,
{
    fn from(edge: &E) -> Self {
        Self::new(0.0, Accrual::from(edge.default_regret()), 0.0, 0)
    }
}

impl Encounter {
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
