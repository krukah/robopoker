use crate::units::Utility;
use crate::*;

/// The memoryless game state for CFR traversal: transitions via actions and
/// payoffs at terminal nodes.
///
/// Keep implementations minimal and local — history tracking belongs in
/// [`CfrInfo`] or [`Encoding`]. The `Copy` bound means complex state should
/// use compact representations (bitboards, packed integers).
pub trait CfrGame: Clone + Copy + Send + Sync {
    type E: CfrEdge;
    type T: CfrTurn;

    fn turn(&self) -> Self::T;
    #[must_use]
    fn apply(&self, edge: Self::E) -> Self;
    fn payoff(&self, turn: Self::T) -> Utility;

    /// What a chance node may deal, which can hang on cards no public menu shows. Empty for a
    /// game with no chance nodes.
    fn deals(&self) -> impl Iterator<Item = Self::E> {
        std::iter::empty()
    }

    /// True where a depth-limited solve stops short of the next deal.
    fn is_frontier(&self) -> bool {
        false
    }
}
