use crate::ParseError;
use pokerkit::*;

/// Pot-relative bet sizing as a fraction.
///
/// Represents raise sizes as `numerator/denominator` of the pot. For example,
/// `Odds::new(1, 2)` means a half-pot bet, `Odds::new(2, 1)` means a 2x pot overbet.
#[derive(Debug, Clone, Copy, Eq, Hash, PartialEq, Ord, PartialOrd)]
pub struct Odds(Chips, Chips);

impl Odds {
    /// Creates new odds from numerator and denominator.
    pub const fn new(n: Chips, d: Chips) -> Self {
        Self(n, d)
    }

    /// Numerator (pot multiplier).
    pub fn numer(&self) -> Chips {
        self.0
    }

    /// Denominator (pot divisor).
    pub fn denom(&self) -> Chips {
        self.1
    }

    /// Reduces fraction to lowest terms.
    fn gcd(a: Chips, b: Chips) -> (Chips, Chips) {
        let (mut x, mut y) = (a, b);
        while y != 0 {
            (x, y) = (y, x % y);
        }
        (a / x, b / x)
    }
}

impl From<Odds> for Probability {
    fn from(odds: Odds) -> Self {
        Probability::from(odds.0) / Probability::from(odds.1)
    }
}

impl From<(Chips, Chips)> for Odds {
    fn from((a, b): (Chips, Chips)) -> Self {
        let (a, b) = Self::gcd(a, b);
        Self(a, b)
    }
}

/// For +N format, odds are 1/N (pot fraction)
/// For -N format, odds are N/1 (overbet or BB multiple)
impl TryFrom<&str> for Odds {
    type Error = ParseError;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        match (s.strip_prefix('+'), s.strip_prefix('-')) {
            (Some(x), _) => Ok(Self::new(1, x.parse()?)),
            (_, Some(x)) => Ok(Self::new(x.parse()?, 1)),
            _ => Err(ParseError::Odds),
        }
    }
}

impl std::fmt::Display for Odds {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let p = Probability::from(*self);
        if p > 1.0 {
            write!(f, "-{}", p.round() as Chips)
        } else {
            write!(f, "+{}", (1.0 / p).round() as Chips)
        }
    }
}

impl Arbitrary for Odds {
    fn random() -> Self {
        use rand::prelude::IndexedRandom;
        let ref mut rng = rand::rng();
        RAISES
            .choose(rng)
            .map(|&(n, d)| Self::new(n, d))
            .expect("RAISES is empty")
    }
}
