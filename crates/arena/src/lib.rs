//! Hand history analysis with AIVAT variance reduction.
//!
//! Statistical evaluation of player performance from stored hand histories,
//! using AIVAT to take the luck of the cards out.
mod evaluation_repository;
pub use evaluation_repository::*;
mod recap;
mod replayer;
pub use recap::*;
pub use replayer::*;
mod aivat;
mod arena_error;
mod metrics;
mod replay;
mod repository;

#[cfg(test)]
mod tests;
pub use aivat::*;
pub use arena_error::*;
pub use metrics::*;
pub use replay::*;
