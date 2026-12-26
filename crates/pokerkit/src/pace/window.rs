/// A player's own clock: how long each decision may run before the table
/// plays the passive action for them. `Off` waits for as long as the room
/// lives, short of [`PACE_ABANDON`](crate::PACE_ABANDON).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum Window {
    Off,
    #[default]
    Ten,
    Twenty,
    Thirty,
    Minute,
}

impl Window {
    pub const fn millis(self) -> Option<u64> {
        match self {
            Self::Off => None,
            Self::Ten => Some(10_000),
            Self::Twenty => Some(20_000),
            Self::Thirty => Some(30_000),
            Self::Minute => Some(60_000),
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Ten => "10s",
            Self::Twenty => "20s",
            Self::Thirty => "30s",
            Self::Minute => "60s",
        }
    }

    pub const fn all() -> [Self; 5] {
        [Self::Off, Self::Ten, Self::Twenty, Self::Thirty, Self::Minute]
    }
}
