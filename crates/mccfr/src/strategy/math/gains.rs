use crate::units::Utility;
use crate::*;

/// What one tree says of an info set: how much more each edge was worth than the policy, and what
/// the policy was worth.
#[derive(Debug, Clone)]
pub struct Gains<E>
where
    E: CfrEdge,
{
    regret: Over<E, Regret>,
    payoff: Utility,
}

impl<E> Default for Gains<E>
where
    E: CfrEdge,
{
    fn default() -> Self {
        Self {
            regret: Over::default(),
            payoff: 0.0,
        }
    }
}

impl<E> Gains<E>
where
    E: CfrEdge,
{
    /// Adds one node of the info set: each edge's counterfactual value, and the policy's own.
    #[must_use]
    pub fn learn(self, values: Over<E, Regret>, payoff: Utility) -> Self {
        let Self {
            mut regret,
            payoff: total,
        } = self;
        values
            .into_iter()
            .inspect(|Scored(_, value)| debug_assert!(value.is_finite()))
            .for_each(|Scored(edge, value)| regret.accumulate(edge, value - payoff));
        Self {
            regret,
            payoff: total + payoff,
        }
    }

    pub fn regret(&self) -> &Over<E, Regret> {
        &self.regret
    }

    pub fn into_regret(self) -> Over<E, Regret> {
        self.regret
    }

    pub fn payoff(&self) -> Utility {
        self.payoff
    }
}
