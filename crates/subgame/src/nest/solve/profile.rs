use crate::*;
use mccfr::*;

/// A blueprint lifted into nest edges.
pub type NestProfile<'blueprint, P> = View<'blueprint, P, NestLens<InfoOf<P>>>;
