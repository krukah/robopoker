use crate::Encounter;

/// An edge and what has been learned of it.
#[derive(Debug, Clone, Copy)]
pub struct Learned<E>(pub E, pub Encounter);
