//! [`OnGrid`] — the blueprint edge behind a solve's own.
use kicker::Edge;
use nlhe::Detour;
use nlhe::NlheEdge;
use subgame::NestEdge;

/// A solver's edge that may be one a player can take from the grid.
pub trait OnGrid {
    /// `None` for chance, and for an off-tree action: those are never the hero's to choose.
    fn on_grid(self) -> Option<Edge>;
}

impl OnGrid for NlheEdge {
    fn on_grid(self) -> Option<Edge> {
        Some(Edge::from(self)).filter(Edge::is_choice)
    }
}

impl OnGrid for NestEdge<NlheEdge, Detour> {
    fn on_grid(self) -> Option<Edge> {
        self.game().and_then(NlheEdge::on_grid)
    }
}
