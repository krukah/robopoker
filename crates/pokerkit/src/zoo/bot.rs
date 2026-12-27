use super::*;

/// A bot we run, named by the two choices that make it: whether it searches, and whether it plays
/// its likeliest action (a Dirac delta) or samples.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct Bot {
    search: bool,
    dirac: bool,
}

impl Default for Bot {
    /// Searches, and mixes as an equilibrium does.
    fn default() -> Self {
        Self::new(true, false)
    }
}

impl std::fmt::Display for Bot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.label())
    }
}

impl std::str::FromStr for Bot {
    type Err = UnknownBot;

    fn from_str(label: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|bot| bot.label() == label.trim())
            .ok_or(UnknownBot)
    }
}

impl Bot {
    pub const ALL: [Self; 4] = [
        Self::new(false, false),
        Self::new(false, true),
        Self::new(true, false),
        Self::new(true, true),
    ];

    pub const fn new(search: bool, dirac: bool) -> Self {
        Self { search, dirac }
    }

    /// Whether it re-solves each postflop decision, or looks every one up.
    pub const fn search(self) -> bool {
        self.search
    }

    /// Whether it plays its likeliest action, or samples.
    pub const fn dirac(self) -> bool {
        self.dirac
    }

    /// Where its policy comes from, then `+dirac` if it sharpens that. Hands are stored under this.
    pub const fn label(self) -> &'static str {
        match (self.search(), self.dirac()) {
            (false, false) => "blueprint",
            (false, true) => "blueprint+dirac",
            (true, false) => "search",
            (true, true) => "search+dirac",
        }
    }

    /// One line for a tooltip.
    pub const fn description(self) -> &'static str {
        match (self.search(), self.dirac()) {
            (false, false) => "Samples the blueprint",
            (false, true) => "Plays the blueprint's likeliest action",
            (true, false) => "Searches each postflop decision, then samples",
            (true, true) => "Searches each postflop decision, then plays the likeliest action",
        }
    }
}
