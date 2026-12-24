//! Directional (turn, edge) pairs for tree traversal: [`Descent`] steps parent → child,
//! [`Ascent`] steps child → parent. Both anchor on the *parent* turn and so carry identical
//! data for a given tree edge.

use super::*;
/// A downward step `(parent_turn, edge)`: the anchor is where you are *before*
/// following `edge` to its child.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Descent<T, E>(pub T, pub E);

/// A game's own downward step: its turn, then its edge.
pub type DescentOf<G> = Descent<<G as crate::CfrGame>::T, <G as crate::CfrGame>::E>;

/// An upward step `(edge, parent_turn)`: the anchor is where you arrive *after*
/// following `edge` in reverse from its child.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Ascent<E, T>(pub E, pub T);

/// Shared accessors for [`Descent`] and [`Ascent`].
///
/// The node slot is whatever sits at the non-edge endpoint; direction only
/// decides which tuple position holds it. Direction-sensitive blankets should
/// name `Descent` or `Ascent` explicitly rather than bound on `Jump`.
pub trait Jump: Copy {
    type N: Copy;
    type E: Copy;

    fn node(self) -> Self::N;
    fn edge(self) -> Self::E;
}

impl<N, E> Jump for Descent<N, E>
where
    N: Copy,
    E: Copy,
{
    type N = N;
    type E = E;

    fn node(self) -> N {
        self.0
    }

    fn edge(self) -> E {
        self.1
    }
}

impl<E, N> Jump for Ascent<E, N>
where
    N: Copy,
    E: Copy,
{
    type N = N;
    type E = E;

    fn node(self) -> N {
        self.1
    }

    fn edge(self) -> E {
        self.0
    }
}

impl<S> Jumps for S
where
    S: IntoIterator,
    S::Item: Jump,
{
}
