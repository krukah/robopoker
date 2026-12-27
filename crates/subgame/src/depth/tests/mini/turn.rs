use mccfr::*;

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub enum MiniTurn<const P: usize> {
    Seat(usize),
    Chance,
    Terminal,
}

impl<const P: usize> CfrTurn for MiniTurn<P> {
    fn chance() -> Self {
        Self::Chance
    }

    fn terminal() -> Self {
        Self::Terminal
    }

    fn players() -> usize {
        P
    }
}

impl<const P: usize> From<usize> for MiniTurn<P> {
    fn from(seat: usize) -> Self {
        Self::Seat(seat % P)
    }
}
