use super::*;
use mccfr::*;

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct MiniInfo<const P: usize> {
    street: usize,
    actions: usize,
}

impl<const P: usize> CfrInfo for MiniInfo<P> {
    type X = Self;
    type Y = ();

    fn public(&self) -> Self::X {
        *self
    }

    fn secret(&self) -> Self::Y {}

    fn join(public: Self, (): ()) -> Self {
        public
    }
}

impl<const P: usize> CfrPublic for MiniInfo<P> {
    type G = MiniGame<P>;

    fn menu(&self) -> impl Iterator<Item = EdgeOf<Self>> + use<P> {
        [MiniEdge::Bet, MiniEdge::Check].into_iter()
    }

    fn count(&self) -> usize {
        2
    }
}

impl<const P: usize> From<MiniGame<P>> for MiniInfo<P> {
    fn from(game: MiniGame<P>) -> Self {
        Self {
            street: game.street(),
            actions: game.actions(),
        }
    }
}
