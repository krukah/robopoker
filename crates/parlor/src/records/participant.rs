use super::*;
use bouncer::Member;
use deuce::Hole;
use pokerkit::*;

impl From<Visibility> for i16 {
    fn from(v: Visibility) -> Self {
        v as i16
    }
}

/// Player participation in a hand.
/// Composite key: (`hand_id`, seat)
#[derive(Debug, Clone)]
pub struct Participant {
    hand: ID<Hand>,
    user: Option<ID<Member>>,
    seat: Position,
    hole: Hole,
    stack: Chips,
    visibility: Visibility,
    pnl: Chips,
}

impl Participant {
    #[must_use]
    pub fn new(hand: ID<Hand>, user: Option<ID<Member>>, seat: Position, hole: Hole, stack: Chips, pnl: Chips) -> Self {
        Self {
            hand,
            user,
            seat,
            hole,
            stack,
            visibility: Visibility::default(),
            pnl,
        }
    }

    #[must_use]
    pub fn with_visibility(
        hand: ID<Hand>,
        user: Option<ID<Member>>,
        seat: Position,
        hole: Hole,
        stack: Chips,
        visibility: Visibility,
        pnl: Chips,
    ) -> Self {
        Self {
            hand,
            user,
            seat,
            hole,
            stack,
            visibility,
            pnl,
        }
    }

    #[must_use]
    pub fn hand(&self) -> ID<Hand> {
        self.hand
    }

    #[must_use]
    pub fn user(&self) -> Option<ID<Member>> {
        self.user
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
    pub fn visibility(&self) -> Visibility {
        self.visibility
    }

    #[must_use]
    pub fn pnl(&self) -> Chips {
        self.pnl
    }

    fn visibility_mut(&mut self) -> &mut Visibility {
        &mut self.visibility
    }

    pub fn show(&mut self) {
        *self.visibility_mut() = Visibility::Showed;
    }

    pub fn muck(&mut self) {
        *self.visibility_mut() = Visibility::Mucked;
    }
}

#[cfg(feature = "server")]
mod schema {
    use super::*;
    use daybook::*;
    use std::sync::OnceLock;

    impl Schema for Participant {
        fn name() -> &'static str {
            players()
        }

        fn columns() -> &'static [tokio_postgres::types::Type] {
            &[
                tokio_postgres::types::Type::UUID,
                tokio_postgres::types::Type::UUID,
                tokio_postgres::types::Type::INT2,
                tokio_postgres::types::Type::INT8,
                tokio_postgres::types::Type::INT2,
                tokio_postgres::types::Type::INT2,
                tokio_postgres::types::Type::INT2,
            ]
        }

        fn creates() -> &'static str {
            static SQL: OnceLock<&str> = OnceLock::<&str>::new();
            SQL.get_or_init(|| {
                daybook::Pool::leaked(format!(
                    "CREATE TABLE IF NOT EXISTS {} (
                    hand_id     UUID NOT NULL REFERENCES {}(id) ON DELETE CASCADE,
                    user_id     UUID REFERENCES {}(id),
                    seat        SMALLINT NOT NULL,
                    hole        BIGINT NOT NULL,
                    stack       SMALLINT NOT NULL,
                    visibility  SMALLINT NOT NULL DEFAULT 0,
                    pnl         SMALLINT NOT NULL DEFAULT 0,
                    PRIMARY KEY (hand_id, seat)
                );",
                    players(),
                    hands(),
                    users()
                ))
            })
        }

        fn indices() -> &'static str {
            static SQL: OnceLock<&str> = OnceLock::<&str>::new();
            SQL.get_or_init(|| {
                daybook::Pool::leaked(format!(
                    "CREATE INDEX IF NOT EXISTS idx_players_user_hand ON {} (user_id, hand_id);",
                    players()
                ))
            })
        }

        fn copy() -> &'static str {
            unimplemented!()
        }

        fn truncates() -> &'static str {
            unimplemented!()
        }

        fn freeze() -> &'static str {
            unimplemented!()
        }
    }
}

#[cfg(feature = "server")]
pokerkit::codec!(Visibility as i16, |v: &Visibility| i16::from(*v), Visibility::from);
