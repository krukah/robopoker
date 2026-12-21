/// A top-level key of a `.phh` TOML table that the parser reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TomlKey {
    Variant,
    Actions,
    Antes,
    BlindsOrStraddles,
    StartingStacks,
    FinishingStacks,
    Players,
}

impl TomlKey {
    /// The key as spelled in the file.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Variant => "variant",
            Self::Actions => "actions",
            Self::Antes => "antes",
            Self::BlindsOrStraddles => "blinds_or_straddles",
            Self::StartingStacks => "starting_stacks",
            Self::FinishingStacks => "finishing_stacks",
            Self::Players => "players",
        }
    }
}

impl std::fmt::Display for TomlKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}
