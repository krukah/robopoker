//! Public state for frontier-augmented games.
use crate::*;
use mccfr::*;

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub enum DepthPublic<X, const D: usize>
where
    X: CfrPublic,
{
    Game(X),
    Pick(X, DepthSeat),
}

impl<X, const D: usize> DepthPublic<X, D>
where
    X: CfrPublic,
{
    pub fn inner(&self) -> X {
        match self {
            Self::Game(x) | Self::Pick(x, _) => *x,
        }
    }

    /// The inner public half where the inner menu is played, `None` at a pick.
    pub fn game(&self) -> Option<X> {
        match self {
            Self::Game(x) => Some(*x),
            Self::Pick(_, _) => None,
        }
    }
}

impl<X, const D: usize> CfrPublic for DepthPublic<X, D>
where
    X: CfrPublic,
{
    type G = DepthGame<X::G, D>;

    fn menu(&self) -> impl Iterator<Item = MenuOf<Self>> + use<X, D> {
        let game = self.game();
        game.as_ref()
            .map(X::menu)
            .into_iter()
            .flatten()
            .map(DepthEdge::Game)
            .chain(
                Continuation::all::<D>()
                    .filter(move |_| game.is_none())
                    .map(DepthEdge::Pick),
            )
    }

    fn count(&self) -> usize {
        self.game().as_ref().map_or(D, X::count)
    }

    fn observed(&self) -> Option<MenuOf<Self>> {
        self.game().as_ref().and_then(X::observed).map(DepthEdge::Game)
    }
}
