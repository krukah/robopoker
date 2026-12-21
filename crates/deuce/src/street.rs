use pokerkit::Arbitrary;
use pokerkit::KMEANS_EQTY_CLUSTER_COUNT;
use pokerkit::KMEANS_FLOP_CLUSTER_COUNT;
use pokerkit::KMEANS_TURN_CLUSTER_COUNT;

/// The four betting rounds in Texas Hold'em. The abstraction hierarchy is
/// built street-by-street: river abstractions come from equity, earlier
/// streets cluster on their distributions over child-street buckets.
///
/// Situation counts vary wildly — 169 preflop, ~1.3M flop, ~14M turn, ~123M
/// river isomorphisms.
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Street {
    #[default]
    Pref = 0isize,
    Flop = 1isize,
    Turn = 2isize,
    Rive = 3isize,
}

impl Street {
    /// All four streets in order.
    #[must_use]
    pub const fn all() -> [Self; 4] {
        [Self::Pref, Self::Flop, Self::Turn, Self::Rive]
    }
    /// Single-character abbreviation for serialization.
    #[must_use]
    pub const fn symbol(&self) -> &'static str {
        match self {
            Self::Pref => "P",
            Self::Flop => "F",
            Self::Turn => "T",
            Self::Rive => "R",
        }
    }
    /// Human-readable name.
    #[must_use]
    pub const fn label(&self) -> &'static str {
        match self {
            Self::Pref => "Preflop",
            Self::Flop => "Flop",
            Self::Turn => "Turn",
            Self::Rive => "River",
        }
    }
    /// The following street. Panics on river.
    #[must_use]
    pub const fn next(&self) -> Self {
        match self {
            Self::Pref => Self::Flop,
            Self::Flop => Self::Turn,
            Self::Turn => Self::Rive,
            Self::Rive => panic!("terminal"),
        }
    }
    /// The preceding street. Panics on preflop.
    #[must_use]
    pub const fn prev(&self) -> Self {
        match self {
            Self::Pref => panic!("starting"),
            Self::Flop => Self::Pref,
            Self::Turn => Self::Flop,
            Self::Rive => Self::Turn,
        }
    }
    /// Number of k-means clusters for this street's abstraction.
    #[must_use]
    pub const fn k(&self) -> usize {
        match self {
            Self::Pref => self.n_isomorphisms(),
            Self::Flop => KMEANS_FLOP_CLUSTER_COUNT,
            Self::Turn => KMEANS_TURN_CLUSTER_COUNT,
            Self::Rive => 0,
        }
    }
    /// Total cards visible to a player (hole + board).
    #[must_use]
    pub const fn n_observed(&self) -> usize {
        match self {
            Self::Pref => 2,
            Self::Flop => 5,
            Self::Turn => 6,
            Self::Rive => 7,
        }
    }
    /// Number of community board cards visible at this street.
    #[must_use]
    pub const fn n_board(&self) -> usize {
        match self {
            Self::Pref => 0,
            Self::Flop => 3,
            Self::Turn => 4,
            Self::Rive => 5,
        }
    }
    /// Cards revealed when transitioning to this street.
    #[must_use]
    pub const fn n_revealed(&self) -> usize {
        match self {
            Self::Pref => 2,
            Self::Flop => 3,
            Self::Turn | Self::Rive => 1,
        }
    }
    /// Number of abstract buckets used for this street.
    #[must_use]
    pub const fn n_abstractions(&self) -> usize {
        match self {
            Self::Pref | Self::Flop | Self::Turn => self.k(),
            Self::Rive => KMEANS_EQTY_CLUSTER_COUNT,
        }
    }
}

#[cfg(not(feature = "shortdeck"))]
impl Street {
    /// Number of possible next-street transitions (remaining cards).
    pub const fn n_children(&self) -> usize {
        match self {
            Self::Pref => 19_600,
            Self::Flop => 0___47,
            Self::Turn => 0___46,
            Self::Rive => panic!("terminal"),
        }
    }
    /// Strategically-distinct situations after suit isomorphism.
    pub const fn n_isomorphisms(&self) -> usize {
        match self {
            Self::Pref => 0_________169,
            Self::Flop => 0___1_286_792,
            Self::Turn => 0__13_960_050,
            Self::Rive => 0_123_156_254,
        }
    }
    /// Total (hole, board) combinations without suit reduction.
    pub const fn n_observations(&self) -> usize {
        match self {
            Self::Pref => 0_______1_326,
            Self::Flop => 0__25_989_600,
            Self::Turn => 0_305_377_800,
            Self::Rive => 2_809_475_760,
        }
    }
}

#[cfg(feature = "shortdeck")]
impl Street {
    #[must_use]
    pub const fn n_children(&self) -> usize {
        match self {
            Self::Pref => 5_984,
            Self::Flop => 0__31,
            Self::Turn => 0__30,
            Self::Rive => panic!("terminal"),
        }
    }

    #[must_use]
    pub const fn n_isomorphisms(&self) -> usize {
        match self {
            Self::Pref => 0__________81,
            Self::Flop => 0_____186_696,
            Self::Turn => 0___1_340_856,
            Self::Rive => 0___7_723_728,
        }
    }

    #[must_use]
    pub const fn n_observations(&self) -> usize {
        match self {
            Self::Pref => 0_________630,
            Self::Flop => 0___3_769_920,
            Self::Turn => 0__29_216_880,
            Self::Rive => 0_175_301_280,
        }
    }
}

impl Street {
    /// Grid dimensions used by the frontend abstraction view (rows, cols).
    #[must_use]
    pub const fn dimension(&self) -> (usize, usize) {
        match self {
            Self::Pref => (13, 13),
            Self::Flop => (16, 08),
            Self::Turn => (12, 12),
            Self::Rive => (10, 10),
        }
    }
}

impl From<isize> for Street {
    fn from(n: isize) -> Self {
        match n {
            0 => Self::Pref,
            1 => Self::Flop,
            2 => Self::Turn,
            3 => Self::Rive,
            x => panic!("no other u8s {x}"),
        }
    }
}

impl From<usize> for Street {
    fn from(n: usize) -> Self {
        match n {
            2 => Self::Pref,
            5 => Self::Flop,
            6 => Self::Turn,
            7 => Self::Rive,
            x => panic!("no other usizes {x}"),
        }
    }
}

/// useful for reference of Postgres `Street::from(i64)` calculation that is done in analysis.sql
impl From<i64> for Street {
    fn from(obs: i64) -> Self {
        Self::from(
            (0u64..8u64)
                .map(|i| obs >> (i * 8))
                .take_while(|bits| *bits > 0)
                .count(),
        )
    }
}

impl std::fmt::Display for Street {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::Pref => write!(f, "preflop"),
            Self::Flop => write!(f, "flop"),
            Self::Turn => write!(f, "turn"),
            Self::Rive => write!(f, "river"),
        }
    }
}

impl TryFrom<&str> for Street {
    type Error = String;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        match s.to_uppercase().chars().next() {
            Some('P') => Ok(Self::Pref),
            Some('F') => Ok(Self::Flop),
            Some('T') => Ok(Self::Turn),
            Some('R') => Ok(Self::Rive),
            _ => Err("invalid street character".to_string()),
        }
    }
}

impl serde::Serialize for Street {
    fn serialize<S>(&self, s: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        s.serialize_str(&self.to_string())
    }
}
impl<'de> serde::Deserialize<'de> for Street {
    fn deserialize<D>(d: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s: String = serde::Deserialize::deserialize(d)?;
        Self::try_from(s.as_str()).map_err(serde::de::Error::custom)
    }
}

impl Arbitrary for Street {
    fn random() -> Self {
        match rand::random_range(0..4) {
            0 => Self::Pref,
            1 => Self::Flop,
            2 => Self::Turn,
            _ => Self::Rive,
        }
    }
}
