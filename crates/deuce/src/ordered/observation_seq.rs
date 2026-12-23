use crate::*;

/// An [`Observation`] enriched with deal-time board ordering.
///
/// Wraps an `Observation` (unordered card sets) together with a [`HandSeq`] for the board's
/// deal order. Derefs to `Observation`, so all existing methods (`pocket`, `public`, `street`,
/// `equity`, `opponents`, `children`, …) work transparently.
///
/// The ordering applies only to the public/board cards. Hole card ordering is not tracked.
#[derive(Copy, Clone, Hash, Eq, PartialEq, Debug)]
pub struct ObservationSeq {
    observation: Observation,
    perm: Lehmer,
}

impl ObservationSeq {
    /// The board as an ordered [`HandSeq`].
    pub fn board(&self) -> HandSeq {
        HandSeq::from((*self.public(), self.perm()))
    }

    pub fn observation(&self) -> Observation {
        self.observation
    }

    /// The board permutation (deal order of community cards).
    pub fn perm(&self) -> Lehmer {
        self.perm
    }
}

impl std::ops::Deref for ObservationSeq {
    type Target = Observation;

    fn deref(&self) -> &Observation {
        &self.observation
    }
}

/// Upgrade an `Observation` with identity (canonical) board ordering.
impl From<Observation> for ObservationSeq {
    fn from(observation: Observation) -> Self {
        Self {
            observation,
            perm: Lehmer::identity(),
        }
    }
}

/// Downgrade to `Observation`, discarding deal order.
impl From<ObservationSeq> for Observation {
    fn from(seq: ObservationSeq) -> Self {
        seq.observation()
    }
}

/// Construct from an explicit `(Observation, Perm)` pair.
impl From<(Observation, Lehmer)> for ObservationSeq {
    fn from((observation, perm): (Observation, Lehmer)) -> Self {
        Self { observation, perm }
    }
}

/// Construct from hole cards and an ordered board slice.
/// The `Perm` is inferred from the slice ordering; the
/// `Observation` is assembled from the underlying card sets.
impl From<(Hole, &[Card])> for ObservationSeq {
    fn from((hole, board): (Hole, &[Card])) -> Self {
        Self {
            observation: Observation::from((Hand::from(hole), board.iter().copied().collect::<Hand>())),
            perm: Lehmer::of(board),
        }
    }
}

impl std::fmt::Display for ObservationSeq {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.observation())
    }
}
