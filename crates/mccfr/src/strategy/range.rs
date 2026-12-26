use crate::*;

/// The hands a player could hold, each with how likely it was to play the line with it.
#[derive(Debug, Clone)]
pub struct Range<T, H>(pub T, pub Posterior<H>)
where
    T: CfrTurn,
    H: Copy + Ord;
