#![doc = include_str!("doc/variant.md")]
use super::*;

/// Namespace UUID v5 for bot identity. Hashing `bot:<label>` under it gives every bot one UUID in
/// every build.
pub const VARIANT_NAMESPACE: uuid::Uuid = uuid::Uuid::from_bytes([
    0x72, 0x6f, 0x62, 0x6f, 0x70, 0x6f, 0x6b, 0x65, 0x72, 0x2e, 0x62, 0x6f, 0x74, 0x73, 0x2e, 0x76,
]);

/// Everyone a benchmark can seat for us: a [`Bot`], or the fish it is measured against.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Variant {
    /// Plays at random, from no blueprint.
    Fish,
    Bot(Bot),
}

impl Variant {
    /// The bots, then the fish.
    pub fn all() -> impl Iterator<Item = Self> {
        Bot::ALL.into_iter().map(Self::Bot).chain([Self::Fish])
    }

    /// The variant a [`label`](Self::label) names.
    pub fn parse(token: &str) -> Option<Self> {
        Self::all().find(|v| v.label() == token.trim())
    }

    /// The bot, unless it is the fish.
    pub const fn bot(self) -> Option<Bot> {
        match self {
            Self::Fish => None,
            Self::Bot(bot) => Some(bot),
        }
    }

    /// The CLI token, the metric label, and what follows `bot:` in the database.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Fish => "fish",
            Self::Bot(bot) => bot.label(),
        }
    }

    /// One line for a tooltip.
    pub const fn description(self) -> &'static str {
        match self {
            Self::Fish => "Plays at random",
            Self::Bot(bot) => bot.description(),
        }
    }

    pub fn username(self) -> String {
        format!("bot:{}", self.label())
    }

    pub fn uuid(self) -> uuid::Uuid {
        uuid::Uuid::new_v5(&VARIANT_NAMESPACE, self.username().as_bytes())
    }
}
