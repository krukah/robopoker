use super::*;
use mccfr::*;
use pokerkit::*;

/// Game state for Rock-Paper-Scissors, encoded as a node index.
///
/// The `u8` encodes position in this enumeration, enabling O(1) state transitions and payoff
/// lookups.
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct RpsGame(u8);

impl CfrGame for RpsGame {
    type E = RpsEdge;
    type T = RpsTurn;
    /// Creates the root game state (node 0, P1 to act).
    fn root() -> Self {
        Self(0)
    }
    /// Returns whose turn it is based on node index.
    fn turn(&self) -> Self::T {
        match self.0 {
            0 => RpsTurn::P1,
            1..=3 => RpsTurn::P2,
            4..=12 => RpsTurn::Terminal,
            _ => unreachable!(),
        }
    }

    /// Applies an action to transition to the next state.
    /// Uses a lookup table based on current node and action.
    fn apply(&self, edge: Self::E) -> Self {
        match (self.0, edge) {
            (0, RpsEdge::R) => Self(1),
            (0, RpsEdge::P) => Self(2),
            (0, RpsEdge::S) => Self(3),
            (1, RpsEdge::R) => Self(4),
            (1, RpsEdge::P) => Self(5),
            (1, RpsEdge::S) => Self(6),
            (2, RpsEdge::R) => Self(7),
            (2, RpsEdge::P) => Self(8),
            (2, RpsEdge::S) => Self(9),
            (3, RpsEdge::R) => Self(10),
            (3, RpsEdge::P) => Self(11),
            (3, RpsEdge::S) => Self(12),
            _ => unreachable!(),
        }
    }

    /// Computes payoff at terminal nodes.
    ///
    /// Uses `ASYMMETRIC_UTILITY` to weight Scissors outcomes differently,
    /// shifting equilibrium away from uniform 1/3 each.
    fn payoff(&self, turn: Self::T) -> Utility {
        const P_WIN: Utility = 1.;
        const S_WIN: Utility = P_WIN * ASYMMETRIC_UTILITY;
        let direction = match turn {
            RpsTurn::P1 => 0. + 1.,
            RpsTurn::P2 => 0. - 1.,
            RpsTurn::Terminal => unreachable!(),
        };
        let payoff = match self.0 {
            7 => 0. + P_WIN,
            5 => 0. - P_WIN,
            6 | 11 => 0. + S_WIN,
            10 | 9 => 0. - S_WIN,
            4 | 8 | 12 => 0.0,
            0..=3 => unreachable!("eval at terminal node, depth > 1"),
            _ => unreachable!(),
        };
        direction * payoff
    }
}
