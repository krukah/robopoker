//! Axis-typed raise grid for action translation.

use super::*;
use crate::*;
use deuce::Street;
use pokerkit::*;

/// The raises one `(street, depth)` cell offers. The variant is the axis they are sized on, so
/// callers dispatch on it to choose the right [`Lattice`] axis.
#[derive(Debug, Clone, Copy, Eq, Hash, PartialEq)]
pub enum Grid {
    /// Big blinds: the preflop opens.
    Opening(&'static [Chips]),
    /// Fractions of the pot, as indices into [`RAISES`]: every other raise. Empty where only
    /// all-in is left.
    Raising(&'static [usize]),
}

impl Grid {
    /// The active regime's cell.
    pub fn at(street: Street, depth: usize) -> Self {
        <dyn Regimen>::active().grid(street, depth)
    }

    /// The cell's edges, read off its static tables without allocating.
    pub fn edges(self) -> impl Iterator<Item = Edge> {
        let (opens, raises): (&'static [Chips], &'static [usize]) = match self {
            Self::Opening(opens) => (opens, &[]),
            Self::Raising(raises) => (&[], raises),
        };
        opens.iter().copied().map(Edge::Open).chain(
            raises
                .iter()
                .map(|&i| RAISES[i])
                .map(|(n, d)| Edge::Raise(Odds::new(n, d))),
        )
    }
}
