//! Raise spot — the four coupled fields describing a chip-amount raise
//! in context: how much, against what pot, on which street, at what
//! depth in the betting tree.

use deuce::*;
use pokerkit::*;

use crate::*;

/// Bundle of `(chips, shove, pot, street, depth)` describing a raise spot.
/// Built from a game by [`GameN::wager`], read against the grid by [`Self::translate`].
#[derive(Debug, Clone, Copy, Eq, Hash, PartialEq)]
pub struct Raise {
    chips: Chips,
    shove: Chips,
    pot: Chips,
    street: Street,
    depth: usize,
}

impl Raise {
    pub fn new(chips: Chips, shove: Chips, pot: Chips, street: Street, depth: usize) -> Self {
        Self {
            chips,
            shove,
            pot,
            street,
            depth,
        }
    }

    pub fn chips(&self) -> Chips {
        self.chips
    }

    /// Chips that would be all-in here.
    pub fn shove(&self) -> Chips {
        self.shove
    }

    pub fn pot(&self) -> Chips {
        self.pot
    }

    pub fn street(&self) -> Street {
        self.street
    }

    pub fn depth(&self) -> usize {
        self.depth
    }

    /// The tree edge this raise reads as under the policy `T`.
    ///
    /// Dispatches to the right axis via [`Grid::at`] (BB-relative for opening spots,
    /// pot-fraction otherwise). All-in is an anchor too: without it an overbet of any size reads
    /// as the largest raise on the grid. `free` is what an off-grid raise hands back.
    pub fn translate<T, F, R>(self, free: F, rng: &mut R) -> Translated<Edge, T::Free<F>>
    where
        T: Translate,
        R: rand::Rng + ?Sized,
    {
        match Grid::at(self.street(), self.depth()) {
            Grid::Opening(_) => self.resolve::<BB, T, _, _>(pokerkit::B_BLIND, free, rng),
            Grid::Raising(_) => self.resolve::<PotFraction, T, _, _>(self.pot(), free, rng),
        }
    }

    /// Resolves against every raise short of all-in, and all-in, in multiples of `unit`. A raise
    /// is anchored at the whole chips it bets, so a bet off the menu reads as its own edge.
    fn resolve<A, T, F, R>(self, unit: Chips, free: F, rng: &mut R) -> Translated<Edge, T::Free<F>>
    where
        A: Axis,
        T: Translate,
        R: rand::Rng + ?Sized,
    {
        let scale = |chips: Chips| f64::from(chips) / f64::from(unit);
        let ref lattice = Edge::raises(self.street(), self.depth())
            .map(|edge| (scale(edge.into_chips(self.pot())), edge))
            .filter(|(anchor, _)| *anchor < scale(self.shove()))
            .chain(std::iter::once((scale(self.shove()), Edge::Shove)))
            .collect::<Lattice<A, Edge>>();
        T::resolve(Scalar::<A>::new(scale(self.chips())), lattice, free, rng)
    }
}
