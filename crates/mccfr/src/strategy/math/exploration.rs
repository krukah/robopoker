use crate::units::*;

/// An info set's two sampling constants, found once for all its edges: the `mass` each
/// [`Flow::sampling_weight`](crate::Flow::sampling_weight) is over, and the `total` those weights
/// come to.
#[derive(Debug, Clone, Copy)]
pub struct Exploration {
    mass: Mass,
    total: Probability,
}

impl Exploration {
    pub fn new(mass: Mass, total: Probability) -> Self {
        Self { mass, total }
    }

    pub fn mass(self) -> Mass {
        self.mass
    }

    pub fn total(self) -> Probability {
        self.total
    }
}
