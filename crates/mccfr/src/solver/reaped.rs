use crate::units::*;

/// What a solve learned about one edge of one info set. Adding another of the same edge pools them,
/// so weigh the policy and value of each by its share first.
///
/// `value` is the edge's [`Profile::action_value`](crate::Profile::action_value).
#[derive(Debug, Clone, Copy)]
pub struct Reaped<E> {
    edge: E,
    policy: Probability,
    visits: u64,
    value: Utility,
    regret: Accrual,
}

impl<E> Reaped<E>
where
    E: Copy,
{
    pub fn new(edge: E, policy: Probability, visits: u64, value: Utility, regret: Accrual) -> Self {
        Self {
            edge,
            policy,
            visits,
            value,
            regret,
        }
    }

    pub fn edge(&self) -> E {
        self.edge
    }

    pub fn policy(&self) -> Probability {
        self.policy
    }

    pub fn visits(&self) -> u64 {
        self.visits
    }

    pub fn value(&self) -> Utility {
        self.value
    }

    pub fn regret(&self) -> Accrual {
        self.regret
    }
}

impl<E> std::ops::Add for Reaped<E>
where
    E: Copy,
{
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            policy: self.policy() + other.policy(),
            visits: self.visits() + other.visits(),
            value: self.value() + other.value(),
            regret: self.regret() + other.regret(),
            ..self
        }
    }
}
