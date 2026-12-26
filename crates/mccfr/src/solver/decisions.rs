use crate::units::Utility;
use crate::*;

/// The minimal update unit for CFR profile learning: one infoset's per-action
/// `regret` increments, the `policy` used this iteration, and the infoset EV.
///
/// [`Solution`] folds these into cumulative regrets and average strategy;
/// `payoff` supplies the frontier values depth-limited search and safe subgame
/// solving need.
#[derive(Clone)]
pub struct Decisions<F>
where
    F: CfrInfo,
{
    info: F,
    policy: Over<EdgeOf<F>, Policy>,
    gains: Gains<EdgeOf<F>>,
}

impl<F> Decisions<F>
where
    F: CfrInfo,
{
    pub fn new(info: F, policy: Over<EdgeOf<F>, Policy>, gains: Gains<EdgeOf<F>>) -> Self {
        Self { info, policy, gains }
    }

    pub fn info(&self) -> &F {
        &self.info
    }

    pub fn regret(&self) -> &Over<EdgeOf<F>, Regret> {
        self.gains.regret()
    }

    pub fn policy(&self) -> &Over<EdgeOf<F>, Policy> {
        &self.policy
    }

    pub fn payoff(&self) -> Utility {
        self.gains.payoff()
    }
}
