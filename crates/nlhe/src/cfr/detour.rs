use super::*;
use kicker::*;
use mccfr::CfrGame;
use nesting::*;

/// An exact action beside the grid edge it reads as: the game plays the action, and the blueprint is
/// asked as though the edge had been taken.
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct Detour {
    action: Action,
    edge: NlheEdge,
    near: bool,
}

impl From<Stride> for Detour {
    fn from(step: Stride) -> Self {
        Self {
            action: step.action(),
            edge: NlheEdge::from(step.edge()),
            near: !step.strays(),
        }
    }
}

impl Detour {
    /// The edge a solve plays for `step`, which never costs it a chip: the grid's own if that comes
    /// to the same state, and otherwise the action itself.
    pub fn read(step: Stride) -> LiveEdge {
        let edge = NlheEdge::from(step.edge());
        if NlheGame::from(step.game()).apply(edge) == NlheGame::from(step.game().apply(step.action())) {
            NestEdge::Game(edge)
        } else {
            NestEdge::Off(Self::from(step))
        }
    }

    pub fn action(&self) -> Action {
        self.action
    }

    pub fn edge(&self) -> NlheEdge {
        self.edge
    }

    /// Whether the grid takes the action for one of its own.
    pub fn near(&self) -> bool {
        self.near
    }
}
