use mccfr::*;

/// The hand a player is to be dealt: one with this secret, or any at all.
#[derive(Debug, Clone, Copy)]
pub struct Deal<T, Y>
where
    T: CfrTurn,
    Y: CfrSecret,
{
    turn: T,
    secret: Option<Y>,
}

/// A [`Deal`] in the game a spec names.
pub type DealOf<N> = Deal<TurnOf<N>, SecretOf<N>>;

impl<T, Y> Deal<T, Y>
where
    T: CfrTurn,
    Y: CfrSecret,
{
    pub fn new(turn: T, secret: Y) -> Self {
        Self {
            turn,
            secret: Some(secret),
        }
    }

    pub fn any(turn: T) -> Self {
        Self { turn, secret: None }
    }

    pub fn turn(&self) -> T {
        self.turn
    }

    pub fn secret(&self) -> Option<Y> {
        self.secret
    }
}
