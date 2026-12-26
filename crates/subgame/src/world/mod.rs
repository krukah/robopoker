//! Safe subgame solving via world-partitioned belief.
//!
//! Implements the safe subgame solving technique from Brown & Sandholm 2017 using world
//! sampling and per-world regret separation.

mod range;
mod solve;

pub use range::*;
pub use solve::*;
