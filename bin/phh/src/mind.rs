//! An [`Agent`] as an [`Oracle`]: the binding between our bots and the evaluation.

use parlor::Agent;
use phh::Oracle;
use phh::Policy;

pub struct Mind(Agent);

impl From<Agent> for Mind {
    fn from(agent: Agent) -> Self {
        Self(agent)
    }
}

impl Oracle for Mind {
    /// What the bot plays, so a searching one solves here.
    fn policy(&self, witness: &kicker::Witness) -> Policy {
        self.0.policy(witness).into_iter().collect()
    }
}
