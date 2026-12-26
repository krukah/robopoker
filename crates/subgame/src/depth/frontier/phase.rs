//! Depth-limiting phase: base game play or progression through the frontier game.
use crate::*;
use mccfr::units::Utility;

/// `Delegate` plays the base game, where a pending deal is the leader's pick. The rest follow
/// that pick: `Led` awaits the other player's, `Staked` prices each reply, `Settled` is over.
#[derive(Debug, Clone, Copy)]
pub enum DepthPhase<const D: usize> {
    Delegate,
    Led(Continuation),
    Staked(Payoffs<D>),
    Settled(Utility),
}
