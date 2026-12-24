//! The two function approximators Deep CFR trains, and [`MockNet`], a tabular reference for both.

mod mock;
mod regret;
mod strategy;

#[cfg(test)]
mod tests;

pub use mock::*;
pub use regret::*;
pub use strategy::*;
