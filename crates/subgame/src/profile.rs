use crate::*;
use mccfr::*;

/// Strips the world tag, then the frontier phase.
pub type SubGameLens<I, const L: usize> = Through<WorldLens<DepthInfo<I, L>>, DepthLens<I, L>>;

/// Local accumulators for a live re-solve, over the blueprint its source reads.
pub type SubGameProfile<'blueprint, P, const L: usize> = Overlay<View<'blueprint, P, SubGameLens<InfoOf<P>, L>>>;
