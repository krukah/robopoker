use crate::Notation;

/// A string that does not parse as kicker notation (sizes, edges, odds,
/// abstractions, turns, states, actions, regime fingerprints).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum NotationError {
    // lint:allow(stringly-error, type-comment) the raw text that failed to parse; no typed value exists yet
    #[error("invalid {notation} `{input}`")]
    Format { notation: Notation, input: String },
    #[error("invalid {notation}: {source}")]
    Number {
        notation: Notation,
        #[source]
        source: std::num::ParseIntError,
    },
    #[error(transparent)]
    Cards(#[from] deuce::CardError),
}

impl NotationError {
    /// `input` is not shaped like a `notation`.
    #[must_use]
    pub fn format(notation: Notation, input: &str) -> Self {
        Self::Format {
            notation,
            input: input.to_string(),
        }
    }
    /// The numeric `notation` component failed to parse.
    pub fn number(notation: Notation) -> impl FnOnce(std::num::ParseIntError) -> Self {
        move |source| Self::Number { notation, source }
    }
}
