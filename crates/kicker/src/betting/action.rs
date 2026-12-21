use crate::Notation;
use crate::NotationError;
use deuce::*;
use pokerkit::*;

const MASK: u32 = 0xFF;
const BITS: u32 = MASK.count_ones();

/// A player decision or chance event in the game.
///
/// Actions represent the atomic transitions in poker: betting decisions made
/// by players (fold, check, call, raise, shove) and chance events (card deals,
/// blind posts). Each variant carries the relevant chip amount or cards.
///
/// Packs into a `u32`: 8 bits of variant tag, the rest chip amount or card data.
#[derive(Debug, Clone, Copy, Eq, Hash, PartialEq, Ord, PartialOrd)]
pub enum Action {
    Draw(Hand),
    Fold,
    Call(Chips),
    Check,
    Raise(Chips),
    Shove(Chips),
    Blind(Chips),
}

impl Action {
    /// True if this is a player decision (not a card deal).
    #[must_use]
    pub fn is_choice(&self) -> bool {
        !self.is_chance()
    }
    /// True if this is a card deal (chance node).
    #[must_use]
    pub fn is_chance(&self) -> bool {
        matches!(self, Action::Draw(_))
    }
    /// True if this is a raise or shove (aggressive action).
    #[must_use]
    pub fn is_aggro(&self) -> bool {
        matches!(self, Action::Raise(_) | Action::Shove(_))
    }
    /// True if this is an all-in bet.
    #[must_use]
    pub fn is_shove(&self) -> bool {
        matches!(self, Action::Shove(_))
    }
    /// True if this is a raise (not all-in).
    #[must_use]
    pub fn is_raise(&self) -> bool {
        matches!(self, Action::Raise(_))
    }
    /// True if this is a blind post.
    #[must_use]
    pub fn is_blind(&self) -> bool {
        matches!(self, Action::Blind(_))
    }
    /// True if this is a fold or check (no chips added).
    #[must_use]
    pub fn is_passive(&self) -> bool {
        matches!(self, Action::Fold | Action::Check)
    }
}

impl Action {
    /// Extracts the dealt cards from a Draw action.
    #[must_use]
    pub fn hand(self) -> Option<Hand> {
        if let Action::Draw(hand) = self { Some(hand) } else { None }
    }
    /// Extracts the chip amount from betting actions.
    #[must_use]
    pub fn amount(&self) -> Option<Chips> {
        match *self {
            Action::Call(amount) | Action::Raise(amount) | Action::Shove(amount) | Action::Blind(amount) => {
                Some(amount)
            }
            _ => None,
        }
    }
    /// Compact symbol for path serialization (e.g., "C100", "R50").
    #[must_use]
    pub fn symbol(&self) -> String {
        match self {
            Action::Fold => "F".to_string(),
            Action::Check => "X".to_string(),
            Action::Draw(h) => format!("{h}"),
            Action::Call(n) => format!("C{n}"),
            Action::Blind(n) => format!("B{n}"),
            Action::Raise(n) => format!("R{n}"),
            Action::Shove(n) => format!("S{n}"),
        }
    }

    #[must_use]
    pub fn label(&self) -> &'static str {
        match self {
            Action::Fold => "Fold",
            Action::Check => "Check",
            Action::Call(_) => "Call",
            Action::Raise(_) => "Raise",
            Action::Shove(_) => "Shove",
            Action::Draw(_) => "Draw",
            Action::Blind(_) => "Blind",
        }
    }

    #[must_use]
    pub fn abbrev(&self) -> &'static str {
        match self {
            Action::Fold => "-",
            Action::Check => "•",
            Action::Call(_) => "=",
            Action::Raise(_) => "+",
            Action::Shove(_) => "!",
            Action::Draw(_) => "?",
            Action::Blind(_) => "$",
        }
    }
}

impl From<Action> for String {
    fn from(action: Action) -> Self {
        action.to_string()
    }
}

impl From<u32> for Action {
    fn from(value: u32) -> Self {
        let kind = value & MASK; // Use lowest 8 bits for action type
        let data = value >> BITS; // Shift right by 8 bits for data
        let [lo, hi, ..] = data.to_le_bytes();
        let bets = Chips::from_le_bytes([lo, hi]);
        match kind {
            0 => Action::Fold,
            1 => Action::Check,
            2 => Action::Call(bets),
            3 => Action::Raise(bets),
            4 => Action::Shove(bets),
            5 => Action::Blind(bets),
            6 => Action::Draw(
                [0, 1, 2]
                    .iter()
                    .map(|i| BITS * i)
                    .map(|r| data >> r)
                    .map(|x| x & MASK)
                    .filter(|&x| x > 0)
                    .map(|x| x.to_le_bytes()[0] - 1)
                    .map(Card::from)
                    .map(Hand::from)
                    .fold(Hand::empty(), Hand::add),
            ),
            _ => panic!("at the disco"),
        }
    }
}

impl From<Action> for u32 {
    fn from(action: Action) -> Self {
        match action {
            Action::Fold => 0,
            Action::Check => 1,
            Action::Call(bets) => 2 | (i32::from(bets).cast_unsigned() << BITS),
            Action::Raise(bets) => 3 | (i32::from(bets).cast_unsigned() << BITS),
            Action::Shove(bets) => 4 | (i32::from(bets).cast_unsigned() << BITS),
            Action::Blind(bets) => 5 | (i32::from(bets).cast_unsigned() << BITS),
            Action::Draw(hand) => {
                6 | (hand
                    .into_iter()
                    .take(3)
                    .map(u8::from)
                    .map(|c| u32::from(c) + 1)
                    .zip(0u32..)
                    .map(|(x, i)| x << (i * BITS))
                    .fold(0u32, |hand, card| hand | card)
                    << BITS)
            }
        }
    }
}
impl TryFrom<&str> for Action {
    type Error = NotationError;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        let invalid = || NotationError::format(Notation::Action, s);
        let parts = s.split_whitespace().collect::<Vec<&str>>();
        let head = parts.first().ok_or_else(invalid)?;
        match head.to_uppercase().as_str() {
            "CHECK" => Ok(Action::Check),
            "FOLD" => Ok(Action::Fold),
            "CALL" => parts
                .get(1)
                .and_then(|n| n.parse().ok())
                .map(Action::Call)
                .ok_or_else(invalid),
            "RAISE" => parts
                .get(1)
                .and_then(|n| n.parse().ok())
                .map(Action::Raise)
                .ok_or_else(invalid),
            "SHOVE" => parts
                .get(1)
                .and_then(|n| n.parse().ok())
                .map(Action::Shove)
                .ok_or_else(invalid),
            "BLIND" => parts
                .get(1)
                .and_then(|n| n.parse().ok())
                .map(Action::Blind)
                .ok_or_else(invalid),
            "DEAL" => Hand::try_from(parts[1..].join(" ").as_str())
                .map(Action::Draw)
                .map_err(NotationError::from),
            _ => Err(invalid()),
        }
    }
}
impl serde::Serialize for Action {
    fn serialize<S>(&self, s: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        s.serialize_str(&self.to_string())
    }
}
impl<'de> serde::Deserialize<'de> for Action {
    fn deserialize<D>(d: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s: String = serde::Deserialize::deserialize(d)?;
        Self::try_from(s.as_str()).map_err(serde::de::Error::custom)
    }
}

impl std::fmt::Display for Action {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Action::Fold => write!(f, "FOLD"),
            Action::Check => write!(f, "CHECK"),
            Action::Draw(hand) => write!(f, "DEAL  {hand}"),
            Action::Call(amount) => write!(f, "CALL  {amount}"),
            Action::Blind(amount) => write!(f, "BLIND {amount}"),
            Action::Raise(amount) => write!(f, "RAISE {amount}"),
            Action::Shove(amount) => write!(f, "SHOVE {amount}"),
        }
    }
}

// SQL codec via the packed i32 representation.
#[cfg(feature = "sql")]
pokerkit::codec!(Action as i32, |a: &Action| u32::from(*a).cast_signed(), |v: i32| Action::from(v.cast_unsigned()));

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bijective_u32() {
        for action in [
            Action::Raise(1),
            Action::Blind(2),
            Action::Call(32767),
            Action::Shove(1738),
            Action::Draw(Hand::try_from("2c Th As").unwrap()),
        ] {
            assert_eq!(action, Action::from(u32::from(action)));
        }
    }
}
