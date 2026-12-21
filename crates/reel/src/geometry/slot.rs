/// The index of a tile within a layer — an edge among a seat's options or a
/// card among a street's reveals. Newtyped so it can never be confused with
/// layer indices, depths, or any other bare usize crossing a boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Slot(usize);

impl Slot {
    #[must_use]
    pub fn new(at: usize) -> Self {
        Self(at)
    }

    #[must_use]
    pub fn raw(&self) -> usize {
        self.0
    }
}
