use crate::Notation;
use crate::NotationError;
use deuce::*;
use pokerkit::*;
use std::hash::Hash;

/// A discrete bucket representing strategically similar hands.
///
/// Abstraction collapses the vast observation space (~3 trillion states) into a manageable
/// number of buckets for strategy storage.
///
/// Packed as `[8 bits street][8 bits index]` in a `u16`.
#[derive(Default, Copy, Clone, Hash, Eq, PartialEq, Debug, PartialOrd, Ord)]
pub struct Abstraction(u16);

const INDEX_MASK: u16 = 0xFF;
const STREET_BITS: u16 = 8;
const STREET_MASK: u16 = 0xFF << STREET_BITS;

impl Abstraction {
    pub const DELIM: &'static str = "::";
    /// Maximum bucket index (for river equity buckets).
    pub const N: usize = pokerkit::KMEANS_EQTY_CLUSTER_COUNT - 1;
    /// Number of equity buckets.
    pub const fn size() -> usize {
        pokerkit::KMEANS_EQTY_CLUSTER_COUNT
    }
    /// Iterates over all river abstractions (equity buckets).
    pub fn range() -> impl Iterator<Item = Self> {
        (0..=Self::N).map(|i| Self::from((Street::Rive, i)))
    }
    /// Extracts the street from the packed representation.
    pub const fn street(&self) -> Street {
        match (self.0 & STREET_MASK) >> STREET_BITS {
            0 => Street::Pref,
            1 => Street::Flop,
            2 => Street::Turn,
            3 => Street::Rive,
            _ => panic!("invalid street"),
        }
    }
    /// Extracts the bucket index.
    pub const fn index(&self) -> usize {
        (self.0 & INDEX_MASK) as usize
    }
    /// All abstractions for a given street.
    pub fn all(street: Street) -> Vec<Self> {
        if street == Street::Rive {
            Self::range().collect()
        } else {
            (0..street.k()).map(|i| Self::from((street, i))).collect()
        }
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "p in [0, 1] rounds into 0..=N")]
    fn quantize(p: Probability) -> usize {
        (p * Numeric::count(Self::N)).round() as usize
    }

    fn floatize(q: usize) -> Probability {
        Numeric::count(q) / Numeric::count(Self::N)
    }
}

impl From<(Street, usize)> for Abstraction {
    fn from((street, index): (Street, usize)) -> Self {
        let hi_bits = (street as u16) << STREET_BITS;
        let lo_bits = u16::from(index.to_le_bytes()[0]) & INDEX_MASK;
        Self(hi_bits | lo_bits)
    }
}

impl From<Street> for Abstraction {
    fn from(street: Street) -> Self {
        Self::from((street, rand::random_range(0..street.n_abstractions())))
    }
}

/// probability isomorphism
///
/// for river, we use a u8 to represent the equity bucket,
/// i.e. Equity(0) is the 0% equity bucket,
/// and Equity(N) is the 100% equity bucket.
impl From<Probability> for Abstraction {
    fn from(p: Probability) -> Self {
        debug_assert!(p >= 0.);
        debug_assert!(p <= 1.);
        Self::from((Street::Rive, Self::quantize(p)))
    }
}

impl From<Abstraction> for Probability {
    fn from(abstraction: Abstraction) -> Self {
        match abstraction.street() {
            Street::Rive => Abstraction::floatize(abstraction.index()),
            _ => unreachable!("no non-river into probability"),
        }
    }
}

/// u16 isomorphism
///
/// conversion to u16 for storage.
impl From<Abstraction> for u16 {
    fn from(a: Abstraction) -> Self {
        a.0
    }
}

impl From<u16> for Abstraction {
    fn from(n: u16) -> Self {
        Self(n)
    }
}

/// i16 isomorphism
///
/// conversion to i16 for SQL storage (SMALLINT).
impl From<Abstraction> for i16 {
    fn from(abstraction: Abstraction) -> Self {
        abstraction.0.cast_signed()
    }
}

impl From<i16> for Abstraction {
    fn from(n: i16) -> Self {
        Self(n.cast_unsigned())
    }
}

/// string isomorphism
impl TryFrom<&str> for Abstraction {
    type Error = NotationError;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        let input = s;
        let s = s.trim().split(Self::DELIM).collect::<Vec<_>>();
        let a = s
            .first()
            .copied()
            .ok_or_else(|| NotationError::format(Notation::Abstraction, input))?;
        let b = s
            .get(1)
            .copied()
            .ok_or_else(|| NotationError::format(Notation::Abstraction, input))?;
        let street = Street::try_from(a).map_err(|_| NotationError::format(Notation::Street, a))?;
        let index = usize::from_str_radix(b, 16).map_err(NotationError::number(Notation::AbstractionIndex))?;
        Ok(Abstraction::from((street, index)))
    }
}

impl std::fmt::Display for Abstraction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{}{:02x}", self.street().symbol(), Self::DELIM, self.index())
    }
}

impl Arbitrary for Abstraction {
    fn random() -> Self {
        let street = Street::Flop;
        let k = street.k();
        let i = rand::random_range(0..k);
        Abstraction::from((street, i))
    }
}

impl serde::Serialize for Abstraction {
    fn serialize<S>(&self, s: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        s.serialize_str(&self.to_string())
    }
}
impl<'de> serde::Deserialize<'de> for Abstraction {
    fn deserialize<D>(d: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s: String = serde::Deserialize::deserialize(d)?;
        Self::try_from(s.as_str()).map_err(serde::de::Error::custom)
    }
}

// SQL codec: a `SMALLINT` column via the packed i16 representation.
#[cfg(feature = "sql")]
pokerkit::codec!(Abstraction as i16, |a: &Abstraction| i16::from(*a), Abstraction::from);

#[cfg(test)]
mod tests {
    use super::*;
    use pokerkit::Arbitrary;
    #[test]
    fn is_quantize_inverse_floatize() {
        for p in (0..=100u8).map(|x| Probability::from(x) / 100.) {
            let q = Abstraction::quantize(p);
            let f = Abstraction::floatize(q);
            assert!((p - f).abs() < 1. / Numeric::count(Abstraction::N));
        }
    }
    #[test]
    fn is_floatize_inverse_quantize() {
        for q in 0..=Abstraction::N {
            let p = Abstraction::floatize(q);
            let i = Abstraction::quantize(p);
            assert_eq!(q, i);
        }
    }
    #[test]
    fn bijective_u16_random() {
        let random = Abstraction::random();
        assert_eq!(random, Abstraction::from(u16::from(random)));
    }
    #[test]
    fn bijective_u16_equity() {
        let equity = Abstraction::from(Observation::from(Street::Rive).equity());
        assert_eq!(equity, Abstraction::from(u16::from(equity)));
    }
    #[test]
    fn bijective_str() {
        let abs = Abstraction::random();
        let str = format!("{abs}");
        assert_eq!(abs, Abstraction::try_from(str.as_str()).unwrap());
    }
    #[test]
    fn street_index_roundtrip() {
        for street in Street::all() {
            for i in 0..street.n_abstractions() {
                let abs = Abstraction::from((street, i));
                assert_eq!(abs.street(), street);
                assert_eq!(abs.index(), i);
            }
        }
    }
}
