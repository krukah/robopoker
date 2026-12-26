use super::*;
use deuce::Street;
use pokerkit::Position;

/// One player's action in a hand, without the state it was taken from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ply {
    seat: Position,
    action: Action,
    street: Street,
}

impl Ply {
    pub fn seat(self) -> Position {
        self.seat
    }

    pub fn action(self) -> Action {
        self.action
    }

    pub fn street(self) -> Street {
        self.street
    }
}

impl From<(Game, Action)> for Ply {
    fn from((game, action): (Game, Action)) -> Self {
        Self {
            seat: game.turn().position(),
            action,
            street: game.street(),
        }
    }
}
