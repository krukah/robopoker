/// Time a player may draw on once their [`Window`](crate::Window) runs out,
/// shared across the session. It starts full and refills a tenth of itself
/// with every hand dealt, so one long think costs the next few hands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum Bank {
    #[default]
    Off,
    Thirty,
    Minute,
    Two,
}

impl Bank {
    pub const fn millis(self) -> u64 {
        match self {
            Self::Off => 0,
            Self::Thirty => 30_000,
            Self::Minute => 60_000,
            Self::Two => 120_000,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Thirty => "30s",
            Self::Minute => "1m",
            Self::Two => "2m",
        }
    }

    pub const fn all() -> [Self; 4] {
        [Self::Off, Self::Thirty, Self::Minute, Self::Two]
    }
}
