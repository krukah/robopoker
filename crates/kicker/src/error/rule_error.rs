use crate::*;

/// An action or history the rules of the game do not allow.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RuleError {
    #[error("illegal action {action:?} at {turn:?}")]
    Illegal { action: Action, turn: Turn },
    #[error("recall is not aligned {0}")]
    Misaligned(Box<Witness>),
    #[error("recall is not playable {0}")]
    Unplayable(Box<Witness>),
    #[error("recall observation is not street-consistent {0}")]
    Inconsistent(Box<Witness>),
}
