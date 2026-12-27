use pokerkit::Probability;

/// How a live solve prices the rest of a hand at its horizon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrontierHyperParams {
    bias: Probability,
    rollouts: usize,
}

impl FrontierHyperParams {
    /// Zero `rollouts` would price nothing, and is taken as one.
    pub fn new(bias: Probability, rollouts: usize) -> Self {
        Self {
            bias,
            rollouts: rollouts.max(1),
        }
    }

    /// How much likelier a [`Bias`](crate::Bias) makes the actions it favors.
    pub fn bias(&self) -> Probability {
        self.bias
    }

    /// Monte Carlo rollouts per price.
    pub fn rollouts(&self) -> usize {
        self.rollouts
    }
}

impl Default for FrontierHyperParams {
    fn default() -> Self {
        Self { bias: 5.0, rollouts: 1 }
    }
}

mccfr::hyperparams!(FrontierHyperParams);
