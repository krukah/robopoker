//! Generic action translation over typed lattices (folded in from the former
//! `dragoman` crate). Game-agnostic: anchors are `f64` + caller payloads on a
//! totally-ordered, axis-tagged scalar, consumed by a `Translate` policy.
mod anchor;
mod axis;
mod bracket;
mod lattice;
mod scalar;
mod snapping;
mod translate;
mod translated;
mod translation;

#[cfg(test)]
mod tests;

pub use anchor::*;
pub use axis::*;
pub use bracket::*;
pub use lattice::*;
pub use scalar::*;
pub use snapping::*;
pub use translate::*;
pub use translated::*;
pub use translation::*;
