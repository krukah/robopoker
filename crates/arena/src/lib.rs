//! Hand history analysis with AIVAT variance reduction.
//!
//! Statistical evaluation of player performance from stored hand histories,
//! using AIVAT to cut variance 10-44x.
mod evaluation_repository;
pub use evaluation_repository::*;
mod recap;
mod replayer;
pub use recap::*;
pub use replayer::*;
mod aivat;
mod arena_error;
mod correction;
mod metrics;
mod replay;
mod repository;

#[cfg(test)]
mod tests;
pub use aivat::*;
pub use arena_error::*;
pub use correction::*;
pub use metrics::*;
pub use replay::*;
