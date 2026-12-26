use super::*;

#[cfg(feature = "server")]
mod lazy;
#[cfg(feature = "server")]
mod lookup;
mod record;
mod strategy;

#[cfg(test)]
mod tests;

#[cfg(feature = "server")]
pub use lazy::*;
#[cfg(feature = "server")]
pub use lookup::*;
pub use record::*;
pub use strategy::*;
