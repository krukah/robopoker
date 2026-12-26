use mccfr::*;

/// The observed game state and action history at the subgame entry point.
///
/// `game` is the head, not a seed, so the states cannot be re-derived from it. Nor does it help to
/// replay the edges: chips would snap, cards deal afresh, and the turns could come out different.
pub struct CfrRecall<G>
where
    G: CfrGame,
{
    descents: Prefix<G>,
    game: G,
}

impl<G> CfrRecall<G>
where
    G: CfrGame,
{
    /// Build a recall from authoritative `(turn, edge)` pairs plus the
    /// current game state. Caller is responsible for ensuring the
    /// descents faithfully describe the trajectory into `game`.
    pub fn new(descents: impl IntoIterator<Item = DescentOf<G>>, game: G) -> Self {
        Self {
            descents: descents.into_iter().collect(),
            game,
        }
    }

    /// The solver-preceding context, already typed as a [`Prefix`] — it
    /// never grows, which is exactly what that marker asserts.
    pub fn descents(&self) -> &Prefix<G> {
        &self.descents
    }

    pub fn game(&self) -> G {
        self.game
    }
}
