use crate::*;
use pokerkit::Arbitrary;

/// A canonical representative of a suit-isomorphic observation class. Suits are interchangeable
/// in poker — only patterns matter, not labels — so many distinct observations are
/// strategically identical; the canonical form comes from applying the appropriate
/// [`Permutation`]. Roughly 4-5x reduction (preflop 1,326 → 169; river 2.8B → 123M).
#[derive(Copy, Clone, Hash, Eq, PartialEq, Debug, PartialOrd, Ord)]
pub struct Isomorphism(pub Observation);

impl From<Observation> for Isomorphism {
    fn from(observation: Observation) -> Self {
        let isomorphism = Permutation::from(&observation);
        let transformed = isomorphism.permute(observation);
        Self(transformed)
    }
}

impl From<Isomorphism> for Observation {
    fn from(equivalence: Isomorphism) -> Self {
        equivalence.0
    }
}

impl From<i64> for Isomorphism {
    fn from(i: i64) -> Self {
        Self(Observation::from(i))
    }
}

impl From<Isomorphism> for i64 {
    fn from(isomorphism: Isomorphism) -> i64 {
        isomorphism.0.into()
    }
}

impl Arbitrary for Isomorphism {
    fn random() -> Self {
        Self::from(Observation::random())
    }
}

impl Isomorphism {
    /// True when the canonicalizing permutation is the identity — i.e. the
    /// observation is already canonical.
    pub fn is_canonical(observation: &Observation) -> bool {
        Permutation::from(observation) == Permutation::identity()
    }
}

impl std::fmt::Display for Isomorphism {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

// SQL codec: a `BIGINT` column via the packed i64 representation.
#[cfg(feature = "sql")]
pokerkit::codec!(Isomorphism as i64, |i: &Isomorphism| i64::from(*i), Isomorphism::from);
