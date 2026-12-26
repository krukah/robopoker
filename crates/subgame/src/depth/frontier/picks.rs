use crate::*;

/// The continuation each player follows past a frontier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Picks {
    own: Continuation,
    other: Continuation,
}

impl Picks {
    /// `leader` picked `lead`, and the other seat answered with `reply`.
    pub fn new(leader: DepthSeat, lead: Continuation, reply: Continuation) -> Self {
        match leader {
            DepthSeat::Internal => Self {
                own: lead,
                other: reply,
            },
            DepthSeat::External => Self {
                own: reply,
                other: lead,
            },
        }
    }

    /// The internal player's.
    pub fn own(self) -> Continuation {
        self.own
    }

    /// The external player's.
    pub fn other(self) -> Continuation {
        self.other
    }
}
