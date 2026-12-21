/// A matrix axis a [`Family`] may sweep, named by its key in `scenarios.json`.
///
/// [`Family`]: crate::Family
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MatrixField {
    Hand,
    HandPair,
    History,
    Edge,
}

impl MatrixField {
    /// The axis a matrix key names, if any.
    #[must_use]
    pub fn parse(key: &str) -> Option<Self> {
        match key {
            "hand" => Some(Self::Hand),
            "hand_pair" => Some(Self::HandPair),
            "history" => Some(Self::History),
            "edge" => Some(Self::Edge),
            _ => None,
        }
    }
}

impl std::fmt::Display for MatrixField {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Hand => "hand",
            Self::HandPair => "hand_pair",
            Self::History => "history",
            Self::Edge => "edge",
        })
    }
}
