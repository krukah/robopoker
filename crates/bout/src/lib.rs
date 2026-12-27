#![doc = include_str!("doc/bout.md")]

pub mod benchmark;
pub mod lineup;
pub mod mirror;
pub mod mode;
pub mod outcome;
pub mod recorder;
pub mod rival;
pub mod runtime;
pub mod stats;
pub mod throttle;

#[cfg(test)]
mod tests;

pub use benchmark::*;
pub use lineup::*;
pub use mirror::*;
pub use mode::*;
pub use outcome::*;
pub use recorder::*;
pub use rival::*;
pub use runtime::*;
pub use stats::*;
pub use throttle::*;
