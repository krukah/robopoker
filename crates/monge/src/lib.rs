//! Optimal transport and Earth Mover's Distance: distances between probability distributions
//! over metric spaces, which is how clustering measures strategic similarity between poker
//! situations.
mod coupling;
mod density;
mod measure;
mod support;

pub use coupling::*;
pub use density::*;
pub use measure::*;
pub use support::*;
