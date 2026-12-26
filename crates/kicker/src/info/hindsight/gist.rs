use super::*;
use pokerkit::*;

/// The street, then a word holding the pot at the start of the street in the low byte and one
/// [`Line::byte`] per earlier street, nearest street first.
#[derive(Debug, Default, Clone, Copy, Eq, Hash, PartialEq, Ord, PartialOrd)]
pub struct Gist {
    street: Myopic,
    lines: u32,
}

impl Gist {
    /// `⌊log₂ banked⌋ + 1`, or zero for an empty pot.
    fn pot(banked: Chips) -> u64 {
        u64::from(u64::from(banked.max(0).cast_unsigned()).bit_width())
    }

    /// The street, summarizing the `earlier` edges before its `Draw`, nearest first. The trailing
    /// `Draw` closes the oldest street.
    pub fn summarize<I>(street: Myopic, banked: Chips, earlier: I) -> Self
    where
        I: Iterator<Item = Edge>,
    {
        Self {
            street,
            lines: earlier
                .chain(std::iter::once(Edge::Draw))
                .fold((Self::pot(banked), 8, Line::default()), |(word, shift, line), edge| {
                    if edge.is_chance() {
                        (word | u64::from(line.byte()) << shift, shift + 8, Line::default())
                    } else {
                        (word, shift, line.push(edge))
                    }
                })
                .0 as u32,
        }
    }

    fn street(&self) -> &Myopic {
        &self.street
    }

    fn lines(&self) -> u32 {
        self.lines
    }

    /// Byte `i`: the pot at 0, then the streets before this one, nearest first.
    pub fn byte(&self, i: usize) -> u8 {
        (self.lines() >> (8 * i)) as u8
    }
}

impl Hindsight for Gist {
    const WORDS: usize = Myopic::WORDS + 1;

    fn recall<I>(banked: Chips, mut past: I) -> Self
    where
        I: Iterator<Item = Edge>,
    {
        Self::summarize(Myopic::recall(banked, past.by_ref()), banked, past)
    }

    fn subgame(&self) -> Subgame {
        self.street().subgame()
    }

    fn words(&self) -> impl Iterator<Item = u64> {
        self.street().words().chain(std::iter::once(u64::from(self.lines())))
    }

    fn unpack<I>(mut words: I) -> Self
    where
        I: Iterator<Item = u64>,
    {
        Self {
            street: Myopic::unpack(words.by_ref()),
            lines: words.next().unwrap_or(0) as u32,
        }
    }
}

impl std::fmt::Display for Gist {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}@{:x}", self.street(), self.lines())
    }
}
