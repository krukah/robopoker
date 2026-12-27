use super::*;
use kicker::Game;
use nesting::*;

/// Any action may be the detour, not only a raise: whoever finds one decides which.
impl Augmentable for NlheGame {
    type Off = Detour;

    fn augment(&self, detour: Detour) -> Self {
        NlheGame::from(Game::from(*self).apply(detour.action()))
    }

    fn standin(detour: Detour) -> NlheEdge {
        detour.edge()
    }

    fn near(detour: Detour) -> bool {
        detour.near()
    }
}
