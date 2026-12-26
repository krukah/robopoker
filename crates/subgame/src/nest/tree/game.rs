//! Game state for off-tree-augmented (nested) subgames.
use crate::*;
use mccfr::units::Utility;
use mccfr::*;

/// Wraps an [`Augmentable`] game with the off-tree payload to splice and the stage it is at. The
/// stage is carried as state because the encoder gets no per-node seed hook under the world and
/// depth wrappers: the nesting solver sets it on the entry it deals, and `apply` advances it.
#[derive(Debug, Clone, Copy)]
pub struct NestGame<G>
where
    G: Augmentable,
{
    inner: G,
    off: G::Off,
    stage: NestStage,
}

impl<G> NestGame<G>
where
    G: Augmentable,
{
    /// The entry node — the one decision point whose menu is augmented.
    pub fn entry(inner: G, off: G::Off) -> Self {
        Self {
            inner,
            off,
            stage: NestStage::Entry,
        }
    }

    /// The wrapped canonical game.
    pub fn inner(&self) -> &G {
        &self.inner
    }

    /// The off-tree payload threaded through this subgame.
    pub fn off(&self) -> G::Off {
        self.off
    }

    pub fn stage(&self) -> NestStage {
        self.stage
    }
}

impl<G> CfrGame for NestGame<G>
where
    G: Augmentable,
{
    type E = NestEdge<G::E, G::Off>;
    type T = G::T;

    fn root() -> Self {
        unreachable!("NestGame must be constructed via new()/entry() with an off-tree payload")
    }

    fn turn(&self) -> Self::T {
        self.inner.turn()
    }

    fn apply(&self, edge: Self::E) -> Self {
        Self {
            inner: match edge {
                NestEdge::Game(e) => self.inner().apply(e),
                NestEdge::Off(o) => self.inner().augment(o),
            },
            stage: match (self.stage(), edge) {
                (NestStage::Entry, NestEdge::Game(_)) => NestStage::Declined,
                (NestStage::Entry, NestEdge::Off(_)) => NestStage::Detoured,
                (stage, _) => stage,
            },
            off: self.off(),
        }
    }

    fn payoff(&self, turn: Self::T) -> Utility {
        self.inner().payoff(turn)
    }

    fn depth(&self) -> usize {
        self.inner.depth()
    }

    /// The blueprint already values the opponent's other actions, so only the detour is solved.
    fn is_frontier(&self) -> bool {
        self.stage() == NestStage::Declined && !self.turn().is_terminal()
    }
}
