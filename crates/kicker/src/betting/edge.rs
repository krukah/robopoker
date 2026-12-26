use super::*;
use crate::ParseError;
use deuce::Street;
use pokerkit::*;
use std::hash::Hash;

/// An abstracted game tree transition.
///
/// Unlike [`Action`] which carries exact chip amounts, `Edge` abstracts
/// betting actions for strategy lookup across different stack depths:
/// `Open` is in BB units, `Raise` is pot-relative.
#[derive(Debug, Clone, Copy, Hash, Ord, PartialOrd, PartialEq, Eq)]
pub enum Edge {
    Draw,
    Fold,
    Check,
    Call,
    Open(Chips),
    Raise(Odds),
    Shove,
}

impl Edge {
    /// True if this is an all-in bet.
    pub fn is_shove(&self) -> bool {
        matches!(self, Edge::Shove)
    }

    /// True if this is a raise (including opens).
    pub fn is_raise(&self) -> bool {
        matches!(self, Edge::Raise(_) | Edge::Open(_))
    }

    /// True if this is a fold.
    pub fn is_folded(&self) -> bool {
        matches!(self, Edge::Fold)
    }

    /// True if this is a chance node (card deal).
    pub fn is_chance(&self) -> bool {
        matches!(self, Edge::Draw)
    }

    /// True if this is aggressive (raise, open, or shove).
    pub fn is_aggro(&self) -> bool {
        self.is_raise() || self.is_shove()
    }

    /// True if this is a player decision.
    pub fn is_choice(&self) -> bool {
        !self.is_chance()
    }
}

impl Edge {
    /// The regret training starts this edge from. Only the ratios between edges matter.
    pub fn bias(&self) -> Utility {
        let b = BiasHyperParams::get();
        match self {
            Edge::Open(_) | Edge::Raise(_) => b.raise(),
            Edge::Check | Edge::Call => b.other(),
            Edge::Shove => b.shove(),
            Edge::Fold => b.folds(),
            Edge::Draw => panic!("chance edges have no learned regret"),
        }
    }
}

impl From<Action> for Edge {
    fn from(action: Action) -> Self {
        match action {
            Action::Fold => Edge::Fold,
            Action::Check => Edge::Check,
            Action::Call(_) => Edge::Call,
            Action::Draw(_) => Edge::Draw,
            Action::Shove(_) => Edge::Shove,
            Action::Raise(_) => panic!("raise must be converted via Game::translate"),
            Action::Blind(_) => panic!("blinds are not in any MCCFR trees"),
        }
    }
}

impl From<Odds> for Edge {
    fn from(odds: Odds) -> Self {
        Edge::Raise(odds)
    }
}

impl Edge {
    /// The raises the active regime offers at `depth` raises into `street`.
    pub fn raises(street: Street, depth: usize) -> impl Iterator<Item = Self> {
        Grid::at(street, depth).edges()
    }

    /// A raise's size on its own axis: big blinds for an open, pots for any other. Zero for the
    /// rest.
    pub fn ratio(self) -> f64 {
        match self {
            Edge::Open(n) => f64::from(n),
            Edge::Raise(odds) => f64::from(odds.numer()) / f64::from(odds.denom()),
            _ => 0.0,
        }
    }

    /// Converts edge to chip amount given pot size.
    pub fn into_chips(self, pot: Chips) -> Chips {
        match self {
            Edge::Open(n) => n * B_BLIND,
            Edge::Raise(odds) => (Utility::from(pot) * Probability::from(odds)) as Chips,
            _ => 0,
        }
    }
}

/// u8 bijection
/// Layout: 1-5 = basic edges, 6-9 = Open(OPENS), 10-19 = Raise(RAISES)
impl From<Edge> for u8 {
    fn from(edge: Edge) -> Self {
        match edge {
            Edge::Draw => 1,
            Edge::Fold => 2,
            Edge::Check => 3,
            Edge::Call => 4,
            Edge::Shove => 5,
            Edge::Open(n) => 6 + OPENS.iter().position(|&b| b == n).expect("invalid open size") as u8,
            Edge::Raise(odds) => {
                10 + RAISES
                    .iter()
                    .position(|&(n, d)| n == odds.numer() && d == odds.denom())
                    .expect("invalid raise odds") as u8
            }
        }
    }
}

impl From<u8> for Edge {
    fn from(value: u8) -> Self {
        match value {
            1 => Edge::Draw,
            2 => Edge::Fold,
            3 => Edge::Check,
            4 => Edge::Call,
            5 => Edge::Shove,
            6..=9 => Edge::Open(OPENS[value as usize - 6]),
            10..=19 => {
                let (n, d) = RAISES[value as usize - 10];
                Edge::Raise(Odds::new(n, d))
            }
            _ => unreachable!("invalid edge encoding: {}", value),
        }
    }
}

/// u64 bijection with backwards compatibility for the old sizing.
/// Old format: tag 4 with bit 19 set = BBs → decoded as Open
/// New format: tag 6 = Open, tag 4 = Raise(Odds)
impl From<u64> for Edge {
    fn from(value: u64) -> Self {
        match value & 0b111 {
            0 => Self::Draw,
            1 => Self::Fold,
            2 => Self::Check,
            3 => Self::Call,
            4 => {
                // Check for old BBs encoding (bit 19 set)
                if value & (1 << 19) != 0 {
                    // Old format: Raise(BBs(n)) → convert to Open(n)
                    Self::Open(((value >> 3) & 0xFF) as Chips)
                } else {
                    // SPR format: Raise(Odds(n, d))
                    Self::Raise(Odds::new(((value >> 3) & 0xFF) as Chips, ((value >> 11) & 0xFF) as Chips))
                }
            }
            5 => Self::Shove,
            6 => Self::Open(((value >> 3) & 0xFF) as Chips),
            _ => unreachable!("invalid edge encoding"),
        }
    }
}
// SQL codec: a `BIGINT` column via the packed u64 representation.
#[cfg(feature = "sql")]
pokerkit::codec!(Edge as i64, |e: &Edge| u64::from(*e).cast_signed(), |v| { Edge::from(v.cast_unsigned()) });

impl From<Edge> for u64 {
    fn from(edge: Edge) -> Self {
        match edge {
            Edge::Draw => 0,
            Edge::Fold => 1,
            Edge::Check => 2,
            Edge::Call => 3,
            Edge::Raise(odds) => {
                4 | (i64::from(odds.numer()).cast_unsigned() << 3) | (i64::from(odds.denom()).cast_unsigned() << 11)
            }
            Edge::Shove => 5,
            Edge::Open(n) => 6 | (i64::from(n).cast_unsigned() << 3),
        }
    }
}

impl TryFrom<&str> for Edge {
    type Error = ParseError;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        match s {
            "?" => Ok(Edge::Draw),
            "F" => Ok(Edge::Fold),
            "*" => Ok(Edge::Call),
            "O" => Ok(Edge::Check),
            "!" => Ok(Edge::Shove),
            s if s.ends_with("bb") => {
                let n = s.strip_suffix("bb").ok_or(ParseError::Edge)?.parse::<Chips>()?;
                Ok(Edge::Open(n))
            }
            s if s.contains(':') => {
                let (n, d) = s.split_once(':').ok_or(ParseError::Edge)?;
                let n = n.parse::<Chips>()?;
                let d = d.parse::<Chips>()?;
                Ok(Edge::Raise(Odds::new(n, d)))
            }
            _ => Err(ParseError::Edge),
        }
    }
}

impl std::fmt::Display for Edge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Edge::Draw => write!(f, "?"),
            Edge::Fold => write!(f, "F"),
            Edge::Call => write!(f, "*"),
            Edge::Check => write!(f, "O"),
            Edge::Shove => write!(f, "!"),
            Edge::Open(n) => write!(f, "{n}bb"),
            Edge::Raise(odds) => write!(f, "{}:{}", odds.numer(), odds.denom()),
        }
    }
}

impl serde::Serialize for Edge {
    fn serialize<S>(&self, s: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        s.serialize_str(&self.to_string())
    }
}

impl<'de> serde::Deserialize<'de> for Edge {
    fn deserialize<D>(d: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s: String = serde::Deserialize::deserialize(d)?;
        Self::try_from(s.as_str()).map_err(serde::de::Error::custom)
    }
}

impl Arbitrary for Edge {
    fn random() -> Self {
        use rand::prelude::IndexedRandom;
        match rand::random_range(0..7) {
            0 => Self::Draw,
            1 => Self::Fold,
            2 => Self::Check,
            3 => Self::Call,
            4 => Self::Shove,
            5 => Self::Open(*OPENS.choose(&mut rand::rng()).unwrap()),
            6 => {
                let &(n, d) = RAISES.choose(&mut rand::rng()).unwrap();
                Self::Raise(Odds::new(n, d))
            }
            _ => unreachable!(),
        }
    }
}
