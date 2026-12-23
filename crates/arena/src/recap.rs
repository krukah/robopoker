use deuce::*;
use kicker::*;
use parlor::records::Hand as HandRecord;
use pokerkit::*;

/// Per-hand result from replaying a stored hand.
#[derive(Debug, Clone)]
pub struct Recap {
    hand: ID<HandRecord>,
    /// The line, rebuilt from the stored plays.
    witness: Witness,
    seat: Position,
    hole: Hole,
    stack: Chips,
    won: Chips,
    pot: Chips,
    street: Street,
    actions: Vec<(Street, Action)>,
}

impl Recap {
    #[expect(clippy::too_many_arguments, reason = "memberwise constructor: one argument per private field")]
    pub fn new(
        hand: ID<HandRecord>,
        witness: Witness,
        seat: Position,
        hole: Hole,
        stack: Chips,
        won: Chips,
        pot: Chips,
        street: Street,
        actions: Vec<(Street, Action)>,
    ) -> Self {
        Self {
            hand,
            witness,
            seat,
            hole,
            stack,
            won,
            pot,
            street,
            actions,
        }
    }

    pub fn hand(&self) -> ID<HandRecord> {
        self.hand
    }

    pub fn witness(&self) -> &Witness {
        &self.witness
    }

    pub fn seat(&self) -> Position {
        self.seat
    }

    pub fn hole(&self) -> Hole {
        self.hole
    }

    pub fn stack(&self) -> Chips {
        self.stack
    }

    pub fn won(&self) -> Chips {
        self.won
    }

    pub fn pot(&self) -> Chips {
        self.pot
    }

    pub fn street(&self) -> Street {
        self.street
    }

    /// Did this seat fold?
    pub fn folded(&self) -> bool {
        self.actions().iter().any(|(_, a)| matches!(a, Action::Fold))
    }

    /// Did the hand reach showdown?
    pub fn showdown(&self) -> bool {
        self.witness().head().is_showdown()
    }

    /// Did this seat voluntarily put chips in preflop?
    pub fn vpip(&self) -> bool {
        self.actions()
            .iter()
            .any(|(s, a)| *s == Street::Pref && matches!(a, Action::Call(_) | Action::Raise(_) | Action::Shove(_)))
    }

    /// Did this seat raise preflop?
    pub fn pfr(&self) -> bool {
        self.actions()
            .iter()
            .any(|(s, a)| *s == Street::Pref && matches!(a, Action::Raise(_) | Action::Shove(_)))
    }

    pub fn actions(&self) -> &[(Street, Action)] {
        &self.actions
    }
}
