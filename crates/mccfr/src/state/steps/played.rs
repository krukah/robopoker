use crate::CfrGame;

/// A state on a line of play, and the edge taken from it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Played<G>(pub G, pub G::E)
where
    G: CfrGame;
