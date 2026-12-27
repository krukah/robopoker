use crate::*;
use mccfr::units::Utility;

/// How far a depth-limited hand has got: the game itself, then the picks at its horizon.
#[derive(Debug, Clone, Copy)]
pub enum DepthPhase<const D: usize> {
    /// The base game, up to and including the first pick.
    Play,
    /// So many players have picked, and another is to.
    Led(usize),
    /// Only the walker is left to pick, and each reply has its price.
    Staked(Payoffs<D>),
    /// Over, and worth this to the walker.
    Settled(Utility),
}
