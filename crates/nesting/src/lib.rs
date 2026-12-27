//! Off-tree action nesting: a solve over menus that gained the actions really taken.
//!
//! [`Nest`] wraps a source whose game is [`Augmentable`]. The solve plays the real action, and the
//! blueprint is asked as though the action's stand-in had been played.

mod augmentable;
mod edge;
mod game;
mod info;
mod lens;
mod off_payload;
mod public;
mod source;

#[cfg(test)]
mod tests;

pub use augmentable::*;
pub use edge::*;
pub use game::*;
pub use info::*;
pub use lens::*;
pub use off_payload::*;
pub use public::*;
pub use source::*;
