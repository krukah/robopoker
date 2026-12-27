use mccfr::units::*;

/// What a solve learned about one edge of the decision it was for.
///
/// `value` is the edge's [`Profile::action_value`](mccfr::Profile::action_value), and `regret` its
/// [`Profile::mean_regret`](mccfr::Profile::mean_regret).
#[derive(Debug, Clone, Copy)]
pub struct Reaped<E> {
    edge: E,
    value: Utility,
    policy: Probability,
    regret: Utility,
}

impl<E> Reaped<E>
where
    E: Copy,
{
    pub fn new(edge: E, policy: Probability, value: Utility, regret: Utility) -> Self {
        Self {
            edge,
            value,
            policy,
            regret,
        }
    }

    pub fn edge(&self) -> E {
        self.edge
    }

    pub fn policy(&self) -> Probability {
        self.policy
    }

    pub fn value(&self) -> Utility {
        self.value
    }

    pub fn regret(&self) -> Utility {
        self.regret
    }
}
