//! Typed lattice index.

/// Index into a [`crate::Lattice`], as a [`crate::Snapping`] policy picks one.
#[derive(Debug, Clone, Copy, Eq, Hash, PartialEq)]
pub struct Anchor(usize);

impl Anchor {
    pub const fn new(idx: usize) -> Self {
        Self(idx)
    }

    /// Index into the originating lattice.
    pub const fn idx(&self) -> usize {
        self.0
    }
}
