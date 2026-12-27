use crate::*;
use mccfr::*;

/// Where a solve stops and the blueprint takes over: the state there, the walk that led to it, and
/// the player it is priced for.
///
/// `prefix` holds the turns as they were walked: replaying edges would round each move and draw
/// chance afresh.
pub struct Horizon<'walk, G>
where
    G: CfrGame,
{
    prefix: &'walk Prefix<G>,
    twin: Twin<G>,
    walker: G::T,
}

impl<'walk, G> Horizon<'walk, G>
where
    G: CfrGame,
{
    pub fn new(prefix: &'walk Prefix<G>, twin: Twin<G>, walker: G::T) -> Self {
        Self { prefix, twin, walker }
    }

    pub fn prefix(&self) -> &'walk Prefix<G> {
        self.prefix
    }

    /// The state itself, which payoffs come from, beside the one to look up.
    pub fn twin(&self) -> Twin<G> {
        self.twin
    }

    pub fn walker(&self) -> G::T {
        self.walker
    }
}
