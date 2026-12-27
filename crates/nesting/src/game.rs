use crate::*;
use mccfr::units::Utility;
use mccfr::*;
use subgame::*;

/// A game that may leave the blueprint's tree, by an off-tree action any player takes. Where one is
/// on offer is not the game's to say: see [`Nest`].
#[derive(Debug, Clone, Copy)]
pub struct NestGame<G>
where
    G: Augmentable,
{
    twin: Twin<G>,
}

impl<G> From<Twin<G>> for NestGame<G>
where
    G: Augmentable,
{
    fn from(twin: Twin<G>) -> Self {
        Self { twin }
    }
}

impl<G> NestGame<G>
where
    G: Augmentable,
{
    /// The way into a solve that plays `line`, after a `past` the blueprint has edges for.
    pub fn entry(past: &Prefix<G>, line: Line<Self>) -> Entry<Self> {
        Entry::new(
            past.iter()
                .map(|Descent(turn, edge)| Descent(*turn, NestEdge::Game(*edge))),
            line,
        )
    }

    pub fn twin(&self) -> &Twin<G> {
        &self.twin
    }

    /// The same point of the solve in another deal, or `None` if the real state maps to nothing.
    pub fn try_map<F>(&self, f: F) -> Option<Self>
    where
        F: Fn(&G) -> Option<G>,
    {
        self.twin().try_map(f).map(Self::from)
    }
}

impl<G> CfrGame for NestGame<G>
where
    G: Augmentable,
{
    type E = NestEdge<G::E, G::Off>;
    type T = G::T;

    fn turn(&self) -> Self::T {
        self.twin().real().turn()
    }

    fn apply(&self, edge: Self::E) -> Self {
        Self::from(match edge {
            NestEdge::Game(edge) => self.twin().apply(edge),
            NestEdge::Off(off) => {
                Twin::new(self.twin().real().augment(off), Some(self.twin().told().apply(G::standin(off))))
            }
        })
    }

    fn payoff(&self, turn: Self::T) -> Utility {
        self.twin().real().payoff(turn)
    }

    fn deals(&self) -> impl Iterator<Item = Self::E> {
        self.twin().real().deals().map(NestEdge::Game)
    }

    fn is_frontier(&self) -> bool {
        self.twin().real().is_frontier()
    }
}
