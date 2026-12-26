use crate::*;

/// Why an action sequence cannot be applied to, or reconstructed as, a legal hand.
#[derive(Debug, thiserror::Error)]
pub enum PlayError {
    #[error("illegal action {action:?} at {turn:?}")]
    Illegal { action: Action, turn: Turn },
    #[error("recall is not aligned {0}")]
    Misaligned(Box<Witness>),
    #[error("recall is not playable {0}")]
    Unplayable(Box<Witness>),
    #[error("recall observation is not street-consistent {0}")]
    Unobservable(Box<Witness>),
}
