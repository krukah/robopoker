use super::*;
use mccfr::*;

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct ToyInfo(i32);

impl From<ToyGame> for ToyInfo {
    fn from(game: ToyGame) -> Self {
        Self(game.pot())
    }
}

impl CfrInfo for ToyInfo {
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

impl CfrPublic for ToyInfo {
    type G = ToyGame;

    fn menu(&self) -> impl Iterator<Item = EdgeOf<Self>> + use<> {
        [ToyEdge::Check, ToyEdge::Bet].into_iter()
    }

    fn count(&self) -> usize {
        2
    }
}
