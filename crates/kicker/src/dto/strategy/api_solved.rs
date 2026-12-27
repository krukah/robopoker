use super::*;
use crate::*;
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Wraps an [`ApiStrategy`] with provenance — which source produced
/// it, how many MCCFR iterations the solver ran (1 for blueprint),
/// and how long the request took on the server. Lets the client
/// surface variance across re-runs of stochastic solvers without
/// changing the policy-rendering path.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiSolved {
    pub kind: Kind,
    pub policy: ApiStrategy,
    pub iterations: u32,
    pub elapsed_ms: u32,
}

impl ApiSolved {
    pub fn kind(&self) -> Kind {
        self.kind
    }

    pub fn policy(&self) -> &ApiStrategy {
        &self.policy
    }

    pub fn iterations(&self) -> u32 {
        self.iterations
    }

    pub fn elapsed_ms(&self) -> u32 {
        self.elapsed_ms
    }

    /// This answer as it plays at `recall`, the hand it was asked about. A blueprint answers in the
    /// words it was told the hand in; a solve knew the real one.
    #[must_use]
    pub fn played<R>(&self, recall: &R) -> Self
    where
        R: Recall,
    {
        let here = |edge: &Edge| match self.kind() {
            Kind::Blueprint => recall.reply(*edge),
            Kind::Solve => *edge,
        };
        let masses = self.policy().accumulated().iter();
        let visits = self.policy().visits().iter();
        Self {
            policy: ApiStrategy {
                choices: recall.menu(),
                accumulated: recall.merge(masses.map(|(edge, mass)| (here(edge), *mass)).collect()),
                visits: visits.map(|(edge, count)| (recall.name(here(edge)), *count)).collect(),
                ..self.policy().clone()
            },
            ..self.clone()
        }
    }
}

impl ApiSolved {
    /// Constructor for the cheap blueprint path — DB lookup, 1 iter,
    /// `elapsed` from the request handler's timer.
    pub fn blueprint(policy: ApiStrategy, elapsed: Duration) -> Self {
        Self {
            kind: Kind::Blueprint,
            policy,
            iterations: 1,
            elapsed_ms: elapsed.as_millis() as u32,
        }
    }
}
