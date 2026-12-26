use mccfr::*;

/// Where a solve stops and the blueprint takes over: the state there, the authoritative walk that
/// led to it, and the player it is priced for.
///
/// `prefix` holds the turns as they were walked: replaying edges would re-snap chips and re-deal
/// cards.
pub struct Horizon<'walk, G>
where
    G: CfrGame,
{
    prefix: &'walk Prefix<G>,
    game: G,
    internal: G::T,
}

impl<'walk, G> Horizon<'walk, G>
where
    G: CfrGame,
{
    pub fn new(prefix: &'walk Prefix<G>, game: G, internal: G::T) -> Self {
        Self { prefix, game, internal }
    }

    pub fn prefix(&self) -> &'walk Prefix<G> {
        self.prefix
    }

    pub fn game(&self) -> &G {
        &self.game
    }

    pub fn internal(&self) -> G::T {
        self.internal
    }
}
