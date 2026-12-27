//! Depth-limited solving for imperfect-information games.
//!
//! Where a solve stops, a single value for the state would not do: it hides that players can still
//! adapt past it. Each player instead picks one of D continuation strategies, at once and in
//! secret (Brown & Sandholm, `NeurIPS` 2018).

mod frontier;
mod solve;
mod tree;

#[cfg(test)]
mod tests;

pub use frontier::*;
pub use solve::*;
pub use tree::*;
