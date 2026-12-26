use super::*;
use pokerkit::*;

/// One earlier street's betting, accumulated nearest edge first: its length, its aggressive
/// edges, and how far before the street's end the last of them fell.
#[derive(Debug, Default, Clone, Copy, Eq, PartialEq)]
pub struct Line {
    length: usize,
    aggro: usize,
    latest: Option<usize>,
}

impl Line {
    /// The line with one more edge, older than every edge already in it.
    #[must_use]
    pub fn push(self, edge: Edge) -> Self {
        Self {
            length: self.length() + 1,
            aggro: self.aggro() + usize::from(edge.is_aggro()),
            latest: self.latest().or(edge.is_aggro().then_some(self.length())),
        }
    }

    fn length(&self) -> usize {
        self.length
    }

    fn aggro(&self) -> usize {
        self.aggro
    }

    fn latest(&self) -> Option<usize> {
        self.latest
    }

    /// Aggressive edges, capped at two: unopened, bet, raised.
    pub fn raises(&self) -> usize {
        self.aggro().min(2)
    }

    /// One more than the last aggressive edge's index modulo [`N`], or zero for a passive
    /// street. Exactly the raiser's seat heads-up, where no fold leaves the street going.
    pub fn raiser(&self) -> usize {
        self.latest().map_or(0, |latest| (self.length() - 1 - latest) % N + 1)
    }

    /// `raises | raiser << 2`.
    pub fn byte(&self) -> u8 {
        (self.raises() | self.raiser() << 2) as u8
    }
}
