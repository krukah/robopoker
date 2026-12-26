use crate::*;
use mccfr::*;

/// A blueprint read at the bucket of each exact hand.
pub type ExactProfile<'blueprint, P, Fine> = View<'blueprint, P, ExactLens<InfoOf<P>, Fine>>;
