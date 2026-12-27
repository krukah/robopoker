use crate::*;

/// One choice on a path: the state it was made in, the infoset the player was in, and the edge they
/// took. [`Node::decisions`] yields these walking up, [`Encoding::choices`] walking down, so reach
/// computations consume either direction identically.
#[derive(Clone, Copy)]
pub struct Choice<F>
where
    F: CfrInfo,
{
    game: GameOf<F>,
    info: InfoOf<F>,
    edge: EdgeOf<F>,
}

impl<F> Choice<F>
where
    F: CfrInfo,
{
    pub fn new(game: GameOf<F>, info: InfoOf<F>, edge: EdgeOf<F>) -> Self {
        Self { game, info, edge }
    }

    fn game(&self) -> &GameOf<F> {
        &self.game
    }

    pub fn turn(&self) -> TurnOf<F> {
        self.game().turn()
    }

    pub fn info(&self) -> &InfoOf<F> {
        &self.info
    }

    pub fn edge(&self) -> &EdgeOf<F> {
        &self.edge
    }

    /// The edge taken, and every other on the menu that comes to the same state. An abstraction may
    /// have several names for one action, and nobody who saw it can tell which was meant.
    pub fn aliases(&self) -> impl Iterator<Item = EdgeOf<F>>
    where
        GameOf<F>: PartialEq,
    {
        let next = self.game().apply(*self.edge());
        std::iter::once(*self.edge()).chain(
            self.info()
                .menu()
                .filter(move |edge| edge != self.edge() && self.game().apply(*edge) == next),
        )
    }
}
