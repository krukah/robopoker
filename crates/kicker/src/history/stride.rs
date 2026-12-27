use super::*;

/// One step of a [`Recall::walk`]: the state a history passed through, the action it took there,
/// and the on-tree edge that reads as.
///
/// The `game` is the real state *before* the action, carrying the community cards actually
/// dealt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stride {
    game: Game,
    action: Action,
    edge: Edge,
    strays: bool,
}

impl Stride {
    /// Reads the `action` taken out of `game`, `depth` raises into the street.
    pub fn read(game: Game, action: Action, depth: usize) -> Self {
        Self {
            edge: game.approximate(action, depth),
            strays: game.strays(action, depth),
            action,
            game,
        }
    }

    /// The same step taken from `game`: another telling of the hand, where the bet still reads as
    /// it was.
    #[must_use]
    pub fn retell(self, game: Game) -> Self {
        Self { game, ..self }
    }

    /// Whose turn it was at this state — [`Turn::Chance`] at a card deal.
    pub fn turn(self) -> Turn {
        self.game().turn()
    }

    /// The state before the action, holding the cards actually dealt.
    pub fn game(self) -> Game {
        self.game
    }

    /// The action as it was played.
    pub fn action(self) -> Action {
        self.action
    }

    /// The [`Game::approximate`] edge for the action taken here.
    pub fn edge(self) -> Edge {
        self.edge
    }

    /// Whether the action was one the grid does not have.
    pub fn strays(self) -> bool {
        self.strays
    }
}
