#![doc = include_str!("doc/players.md")]

#[cfg(feature = "server")]
mod bots;
mod fish;
#[cfg(feature = "cli")]
mod human;
#[cfg(feature = "server")]
mod hydration;
mod players;
mod roster;

#[cfg(feature = "server")]
pub use bots::*;
pub use fish::*;
#[cfg(feature = "cli")]
pub use human::*;
#[cfg(feature = "server")]
pub use hydration::*;
pub use players::*;
pub use roster::*;
