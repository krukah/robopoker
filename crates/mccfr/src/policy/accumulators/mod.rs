mod schedule;
pub use schedule::*;

mod constant;
mod exponential;
mod linear;
mod quadratic;

#[cfg(test)]
mod tests;

pub use constant::*;
pub use exponential::*;
pub use linear::*;
pub use quadratic::*;

use crate::units::*;
