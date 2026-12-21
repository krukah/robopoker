//! Typed lattice index.

/// Opaque index into a [`crate::Lattice`]. Constructed only by the crate;
/// callers receive these from [`crate::Lattice::bracket`] or
/// `Translation::resolve` and pattern-match.
#[derive(Debug, Clone, Copy, Eq, Hash, PartialEq)]
pub struct Anchor(usize);

impl Anchor {
    #[must_use]
    pub const fn new(idx: usize) -> Self {
        Self(idx)
    }

    /// Index into the originating lattice.
    #[must_use]
    pub const fn idx(&self) -> usize {
        self.0
    }
}
