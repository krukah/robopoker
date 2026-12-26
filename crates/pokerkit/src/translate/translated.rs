//! Unified resolution result type.

/// Outcome of a [`crate::Translate`] policy against a [`crate::Lattice`] and a
/// [`crate::Scalar`]: `Snap` carries a canonical lattice payload `P`, `Free` hands the caller's
/// off-grid value `F` back verbatim. A snapping policy has `F = !`, so it cannot build a `Free`.
#[derive(Debug, Clone, Copy, Eq, Hash, PartialEq)]
pub enum Translated<P, F> {
    Snap(P),
    Free(F),
}

impl<P, F> Translated<P, F> {
    pub fn map<Q, M>(self, map: M) -> Translated<Q, F>
    where
        M: FnOnce(P) -> Q,
    {
        match self {
            Self::Snap(payload) => Translated::Snap(map(payload)),
            Self::Free(free) => Translated::Free(free),
        }
    }
}

impl<P> Translated<P, !> {
    pub fn snapped(self) -> P {
        match self {
            Self::Snap(payload) => payload,
        }
    }
}
