use crate::units::*;

/// How likely play is to follow a path, and how likely sampling was to: their ratio corrects a
/// sampled value for how it was found.
#[derive(Debug, Clone, Copy)]
pub struct Reach {
    policy: Probability,
    sample: Probability,
}

impl Default for Reach {
    fn default() -> Self {
        Self {
            policy: 1.0,
            sample: 1.0,
        }
    }
}

impl Reach {
    /// One step further along the path.
    #[must_use]
    pub fn step(self, policy: Probability, sample: Probability) -> Self {
        Self {
            policy: self.policy() * policy,
            sample: self.sample() * sample,
        }
    }

    fn policy(self) -> Probability {
        self.policy
    }

    fn sample(self) -> Probability {
        self.sample
    }

    pub fn ratio(self) -> Utility {
        self.policy() / self.sample()
    }
}
