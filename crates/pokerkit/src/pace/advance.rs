/// Whether the next hand deals itself once the last one's result has had its
/// beat, or waits for the player to ask for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum Advance {
    #[default]
    Auto,
    Manual,
}

impl Advance {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::Manual => "Manual",
        }
    }

    pub const fn all() -> [Self; 2] {
        [Self::Auto, Self::Manual]
    }
}
