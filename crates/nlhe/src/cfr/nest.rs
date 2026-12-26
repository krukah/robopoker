use super::*;
use kicker::Game;
use subgame::*;

/// The one game-specific seam. The off-tree payload is a full [`kicker::Action`] — the
/// same thing `Game::translate` already hands back in its `Translated::Free`
/// arm, beside its grid stand-in — so `augment` is just a literal `Game::apply` with no knowledge of
/// *what* the action is (raise, or otherwise). Nothing here assumes "off-tree
/// == raise"; the caller decides the action, this only applies it.
impl Augmentable for NlheGame {
    type Off = Detour;

    fn augment(&self, detour: Detour) -> Self {
        NlheGame::from(Game::from(*self).apply(detour.action()))
    }

    fn standin(detour: Detour) -> NlheEdge {
        detour.edge()
    }
}
