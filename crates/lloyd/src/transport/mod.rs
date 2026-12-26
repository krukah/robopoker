use super::*;

mod emd;
mod heuristic;
mod phi;
mod potential;
mod scratch;
mod sinkhorn;

#[cfg(test)]
mod tests;

pub use emd::*;
pub use heuristic::*;
pub use phi::*;
pub use potential::*;
use scratch::*;
pub use sinkhorn::*;
