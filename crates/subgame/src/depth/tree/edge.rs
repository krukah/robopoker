use crate::*;
use mccfr::units::*;
use mccfr::*;
use monge::Support;

/// Base game edges extended with continuation choices.
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub enum DepthEdge<E, const D: usize>
where
    E: CfrEdge,
{
    /// A regular game action.
    Game(E),
    /// The strategy to follow past the horizon.
    Pick(Continuation),
}

impl<E, const D: usize> DepthEdge<E, D>
where
    E: CfrEdge,
{
    /// The wrapped game edge, if this is not a continuation pick.
    pub fn game(self) -> Option<E> {
        match self {
            Self::Game(e) => Some(e),
            Self::Pick(_) => None,
        }
    }

    /// The continuation picked, if this is not a game edge.
    pub fn pick(self) -> Option<Continuation> {
        match self {
            Self::Game(_) => None,
            Self::Pick(k) => Some(k),
        }
    }
}

impl<E, const D: usize> Support for DepthEdge<E, D> where E: CfrEdge {}
impl<E, const D: usize> CfrEdge for DepthEdge<E, D>
where
    E: CfrEdge,
{
    fn default_regret(&self) -> Utility {
        match self {
            Self::Game(e) => e.default_regret(),
            Self::Pick(_) => 0.0,
        }
    }
}
