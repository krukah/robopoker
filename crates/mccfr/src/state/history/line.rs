//! A hand told in full by where it started and what was done.
use crate::*;

/// A line of play seen from one seat, for a game whose edges name everything that happened,
/// chance included: the deal it started on, and every edge since.
#[derive(Debug, Clone)]
pub struct Line<G>
where
    G: CfrGame,
{
    hero: G::T,
    root: G,
    edges: Vec<G::E>,
}

impl<G> Line<G>
where
    G: CfrGame,
{
    pub fn new<I>(hero: G::T, root: G, edges: I) -> Self
    where
        I: IntoIterator<Item = G::E>,
    {
        Self {
            hero,
            root,
            edges: edges.into_iter().collect(),
        }
    }

    /// Whose cards are known.
    pub fn hero(&self) -> G::T {
        self.hero
    }

    pub fn root(&self) -> G {
        self.root
    }

    /// Where the line has got to.
    pub fn head(&self) -> G {
        self.edges().iter().fold(self.root(), |game, edge| game.apply(*edge))
    }

    /// The same edges played from another deal: each state, and the edge taken from it.
    pub fn steps(&self, root: G) -> impl Iterator<Item = Played<G>> {
        self.edges().iter().scan(root, |game, edge| {
            let from = *game;
            *game = game.apply(*edge);
            Some(Played(from, *edge))
        })
    }

    /// Every edge played, from the root on.
    pub fn edges(&self) -> &[G::E] {
        &self.edges
    }
}
