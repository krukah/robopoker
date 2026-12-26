use crate::*;

/// What a [`Tree`] keeps at each node: the state there, and the information set it is in.
#[derive(Clone, Copy)]
pub struct Vertex<F>
where
    F: CfrInfo,
{
    game: GameOf<F>,
    info: F,
}

impl<F> Vertex<F>
where
    F: CfrInfo,
{
    pub fn new(game: GameOf<F>, info: F) -> Self {
        Self { game, info }
    }

    pub fn game(&self) -> &GameOf<F> {
        &self.game
    }

    pub fn info(&self) -> &F {
        &self.info
    }
}
