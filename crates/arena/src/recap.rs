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
    #[must_use]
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

    #[must_use]
    pub fn hand(&self) -> ID<HandRecord> {
        self.hand
    }

    #[must_use]
    pub fn witness(&self) -> &Witness {
        &self.witness
    }

    #[must_use]
    pub fn seat(&self) -> Position {
        self.seat
    }

    #[must_use]
    pub fn hole(&self) -> Hole {
        self.hole
    }

    #[must_use]
    pub fn stack(&self) -> Chips {
        self.stack
    }

    #[must_use]
    pub fn won(&self) -> Chips {
        self.won
    }

    #[must_use]
    pub fn pot(&self) -> Chips {
        self.pot
    }

    #[must_use]
    pub fn street(&self) -> Street {
        self.street
    }

    /// Did this seat fold?
    #[must_use]
    pub fn folded(&self) -> bool {
        self.actions().iter().any(|(_, a)| matches!(a, Action::Fold))
    }

    /// Did the hand reach showdown?
    #[must_use]
    pub fn showdown(&self) -> bool {
        self.witness().head().is_showdown()
    }

    /// Did this seat voluntarily put chips in preflop?
    #[must_use]
    pub fn vpip(&self) -> bool {
        self.actions()
            .iter()
            .any(|(s, a)| *s == Street::Pref && matches!(a, Action::Call(_) | Action::Raise(_) | Action::Shove(_)))
    }

    /// Did this seat raise preflop?
    #[must_use]
    pub fn pfr(&self) -> bool {
        self.actions()
            .iter()
            .any(|(s, a)| *s == Street::Pref && matches!(a, Action::Raise(_) | Action::Shove(_)))
    }

    #[must_use]
    pub fn actions(&self) -> &[(Street, Action)] {
        &self.actions
    }
}
