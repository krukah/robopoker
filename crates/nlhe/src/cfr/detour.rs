use super::*;
use kicker::Action;
use kicker::Game;

/// An off-tree action beside the grid edge it translates to: the game plays the action, and the
/// blueprint is read as though the edge had been taken.
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct Detour {
    action: Action,
    edge: NlheEdge,
}

impl Detour {
    /// `depth` counts the street's trailing aggression, which picks the grid.
    pub fn new(game: &Game, action: Action, depth: usize) -> Self {
        Self {
            action,
            edge: NlheEdge::from(game.approximate(action, depth)),
        }
    }

    pub fn action(&self) -> Action {
        self.action
    }

    pub fn edge(&self) -> NlheEdge {
        self.edge
    }
}
