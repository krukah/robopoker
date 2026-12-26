use super::*;
use pokerkit::*;

/// The street, then every earlier edge, `Draw`s included, oldest first.
#[derive(Debug, Default, Clone, Copy, Eq, Hash, PartialEq, Ord, PartialOrd)]
pub struct Verbatim {
    street: Myopic,
    earlier: Path<HINDSIGHT_WORDS>,
}

impl Verbatim {
    fn street(&self) -> &Myopic {
        &self.street
    }

    pub(super) fn earlier(&self) -> &Path<HINDSIGHT_WORDS> {
        &self.earlier
    }
}

impl Hindsight for Verbatim {
    const WORDS: usize = Myopic::WORDS + HINDSIGHT_WORDS;

    /// Keeps the nearest [`Path::CAPACITY`] earlier edges: every grid hand fits, a live hand
    /// may not.
    fn recall<I>(banked: Chips, mut past: I) -> Self
    where
        I: Iterator<Item = Edge>,
    {
        Self {
            street: Myopic::recall(banked, past.by_ref()),
            earlier: past
                .take(Path::<HINDSIGHT_WORDS>::CAPACITY)
                .collect::<Path<HINDSIGHT_WORDS>>()
                .rev()
                .collect(),
        }
    }

    fn subgame(&self) -> Subgame {
        self.street().subgame()
    }

    fn words(&self) -> impl Iterator<Item = u64> {
        self.street().words().chain(self.earlier().words())
    }

    fn unpack<I>(mut words: I) -> Self
    where
        I: Iterator<Item = u64>,
    {
        Self {
            street: Myopic::unpack(words.by_ref()),
            earlier: Path::from(std::array::from_fn(|_| words.next().unwrap_or(0))),
        }
    }
}

impl std::fmt::Display for Verbatim {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}@{}", self.street(), self.earlier())
    }
}
