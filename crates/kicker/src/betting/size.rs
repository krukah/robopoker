use super::*;
use crate::Notation;
use crate::NotationError;
use deuce::*;
use pokerkit::*;

/// Abstract bet sizing for `Edge::Raise`.
///
/// Two interpretation modes:
/// - `SPR(n, d)`: Pot-relative sizing as fraction n/d (e.g., `SPR(1, 2)` = half pot)
/// - `BBs(n)`: BB-relative sizing for preflop opens (e.g., `BBs(3)` = 3BB)
#[derive(Debug, Clone, Copy, Eq, Hash, PartialEq, Ord, PartialOrd)]
pub enum Size {
    SPR(Chips, Chips),
    BBs(Chips),
}

impl Size {
    /// Converts Size to chip amount.
    pub fn into_chips(self, pot: Chips) -> Chips {
        match self {
            Self::SPR(n, d) => Numeric::chips(Utility::from(pot) * Utility::from(n) / Utility::from(d)),
            Self::BBs(n) => n * pokerkit::B_BLIND,
        }
    }

    /// Converts to Odds for interop with code expecting Odds type.
    /// BBs variant returns synthetic n:1 odds.
    pub fn odds(self) -> Odds {
        match self {
            Self::SPR(n, d) => Odds::new(n, d),
            Self::BBs(n) => Odds::new(n, 1),
        }
    }

    /// Returns the equivalent SPR form for backwards compatibility.
    /// BBs(n) maps to SPR(n, 1), SPR stays unchanged.
    #[must_use]
    pub fn as_spr(self) -> Self {
        match self {
            Self::BBs(n) => Self::SPR(n, 1),
            spr @ Self::SPR(..) => spr,
        }
    }

    /// Translate a [`Raise`] under a [`Translation`].
    ///
    /// Dispatches to the right axis via [`Self::grid`] (BB-relative for opening
    /// spots, pot-fraction otherwise). [`Translated::Snap`] when the resolved
    /// anchor is a canonical `Size`, [`Translated::Free`] when the policy
    /// injected the observed amount as a fresh anchor.
    pub fn translate<R>(raise: Raise, policy: &Translation, rng: &mut R) -> Translated<Self, Chips>
    where
        R: rand::Rng + ?Sized,
    {
        // Precondition: caller has checked Edge::raises(...).is_empty() and short-circuited the
        // depth-overflow case.
        match Self::grid(raise.street(), raise.depth()) {
            None => Translated::Snap(Self::SPR(1, 1)),
            Some(Grid::Opening(bbs)) => Self::translate_axis::<BB, _>(
                raise.chips(),
                f64::from(raise.chips()) / f64::from(pokerkit::B_BLIND),
                bbs.iter().map(|&n| (f64::from(n), Self::BBs(n))),
                *policy,
                rng,
            ),
            Some(Grid::Postflop(idx)) => Self::translate_axis::<PotFraction, _>(
                raise.chips(),
                f64::from(raise.chips()) / f64::from(raise.pot()),
                idx.iter().map(|&i| {
                    let (n, d) = RAISES[i];
                    (f64::from(n) / f64::from(d), Self::SPR(n, d))
                }),
                *policy,
                rng,
            ),
        }
    }

    fn translate_axis<A, R>(
        chips: Chips,
        observed: f64,
        pairs: impl IntoIterator<Item = (f64, Self)>,
        policy: Translation,
        rng: &mut R,
    ) -> Translated<Self, Chips>
    where
        A: Axis,
        R: rand::Rng + ?Sized,
    {
        let lat = pairs.into_iter().collect::<Lattice<A, Self>>();
        let obs = Scalar::<A>::new(observed);
        policy.resolve(obs, &lat, chips, rng)
    }

    /// Returns the axis-typed raise grid for a given street and depth.
    /// `None` if depth exceeds [`pokerkit::MAX_RAISE_REPEATS`].
    pub fn grid(street: Street, depth: usize) -> Option<Grid> {
        <dyn Regimen>::active().grid(street, depth)
    }

    /// Available raise sizes for a cell.
    pub fn raises(street: Street, depth: usize) -> impl Iterator<Item = Self> {
        Self::sized(Self::grid(street, depth))
    }

    /// The sizes a grid cell holds, read off its static tables without allocating. No cell, no sizes.
    pub fn sized(grid: Option<Grid>) -> impl Iterator<Item = Self> {
        let (opens, raises): (&'static [Chips], &'static [usize]) = match grid {
            None => (&[], &[]),
            Some(Grid::Opening(bbs)) => (bbs, &[]),
            Some(Grid::Postflop(idx)) => (&[], idx),
        };
        opens
            .iter()
            .map(|&n| Self::BBs(n))
            .chain(raises.iter().map(|&i| RAISES[i]).map(|(n, d)| Self::SPR(n, d)))
    }
}

impl From<Odds> for Size {
    fn from(odds: Odds) -> Self {
        Self::SPR(odds.numer(), odds.denom())
    }
}

/// u8 bijection: encodes to values 6-19 to avoid collision with Edge's 1-5.
/// Layout: 6-9 = BBs(OPENS[i-6]), 10-19 = SPR(RAISES[i-10])
impl From<Size> for u8 {
    fn from(size: Size) -> Self {
        match size {
            Size::BBs(n) => OPENS
                .iter()
                .zip(6u8..)
                .find_map(|(&b, i)| (b == n).then_some(i))
                .expect("invalid blinds value"),
            Size::SPR(n, d) => RAISES
                .iter()
                .zip(10u8..)
                .find_map(|(&(rn, rd), i)| (rn == n && rd == d).then_some(i))
                .expect("invalid SPR value"),
        }
    }
}

impl From<u8> for Size {
    fn from(value: u8) -> Self {
        match value {
            6..=9 => Self::BBs(OPENS[value as usize - 6]),
            10..=19 => {
                let (n, d) = RAISES[value as usize - 10];
                Self::SPR(n, d)
            }
            _ => panic!("invalid size encoding: {value}"),
        }
    }
}

/// u64 bijection: tag in low bits, value in high bits
impl From<Size> for u64 {
    fn from(size: Size) -> Self {
        match size {
            Size::BBs(n) => (1 << 19) | (i64::from(n).cast_unsigned() << 3),
            Size::SPR(n, d) => (i64::from(n).cast_unsigned() << 3) | (i64::from(d).cast_unsigned() << 11),
        }
    }
}

impl From<u64> for Size {
    fn from(value: u64) -> Self {
        if value & (1 << 19) != 0 {
            Self::BBs(((value >> 3) & 0xFF) as Chips)
        } else {
            Self::SPR(((value >> 3) & 0xFF) as Chips, ((value >> 11) & 0xFF) as Chips)
        }
    }
}

impl std::fmt::Display for Size {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::SPR(n, d) => write!(f, "{n}:{d}"),
            Self::BBs(n) => write!(f, "{n}bb"),
        }
    }
}

impl TryFrom<&str> for Size {
    type Error = NotationError;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        if let Some(bb) = s.strip_suffix("bb") {
            return bb
                .parse::<Chips>()
                .map(Self::BBs)
                .map_err(NotationError::number(Notation::BbSize));
        }
        if let Some((n, d)) = s.split_once(':') {
            let n = n
                .parse::<Chips>()
                .map_err(NotationError::number(Notation::SprNumerator))?;
            let d = d
                .parse::<Chips>()
                .map_err(NotationError::number(Notation::SprDenominator))?;
            return Ok(Self::SPR(n, d));
        }
        Err(NotationError::format(Notation::Size, s))
    }
}

impl Arbitrary for Size {
    fn random() -> Self {
        use rand::prelude::IndexedRandom;
        let ref mut rng = rand::rng();
        let all_sizes = OPENS
            .iter()
            .map(|&n| Self::BBs(n))
            .chain(RAISES.iter().map(|&(n, d)| Self::SPR(n, d)))
            .collect::<Vec<Self>>();
        *all_sizes.choose(rng).expect("sizes empty")
    }
}
