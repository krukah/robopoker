#![doc = include_str!("../doc/agree.md")]

use crate::*;
use deuce::*;
use kicker::*;
use pokerkit::*;

/// Likelihood floor, so one impossible action cannot swallow the mean.
///
/// A played action our blueprint assigns zero mass scores as if it had this
/// much — about a 1-in-1000 call. [`Agreement::impossible`] counts them so the
/// floor never hides how often it fired.
pub(crate) const FLOOR: Probability = 0.001;

/// What the blueprint said, against what was played, at one spot.
#[derive(Debug, Clone)]
pub struct Verdict {
    street: Street,
    played: Edge,
    chosen: Edge,
    likelihood: Probability,
    choices: usize,
}

impl Verdict {
    /// Scores one spot against a strategy's distribution over edges.
    pub fn new(spot: &Spot, policy: &Policy) -> Option<Self> {
        Some(Self {
            street: spot.street(),
            played: spot.edge(),
            chosen: policy.favorite()?,
            likelihood: policy.mass(spot.edge()),
            choices: policy.len(),
        })
    }

    pub fn street(&self) -> Street {
        self.street
    }

    /// The edge Pluribus's action snapped to.
    pub fn played(&self) -> Edge {
        self.played
    }

    /// The edge our blueprint would have taken.
    pub fn chosen(&self) -> Edge {
        self.chosen
    }

    /// Our probability on the action actually played.
    pub fn likelihood(&self) -> Probability {
        self.likelihood
    }

    pub fn agrees(&self) -> bool {
        self.played() == self.chosen()
    }
}

impl Verdict {
    pub fn choices(&self) -> usize {
        self.choices
    }
}

#[cfg(any(test, feature = "fixtures"))]
impl Verdict {
    /// A flop verdict over four choices, for suites that need no hand.
    pub fn flop(played: Edge, chosen: Edge, likelihood: Probability) -> Self {
        Self {
            street: Street::Flop,
            played,
            chosen,
            likelihood,
            choices: 4,
        }
    }
}
