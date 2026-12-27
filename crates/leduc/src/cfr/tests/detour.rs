use crate::*;
use nesting::*;

/// An off-tree raise the same size as the one on the tree. The solve cannot tell them apart by
/// their chips, so what it should make of the hand past it is known exactly.
impl Augmentable for LeducGame {
    type Off = ();

    fn augment(&self, (): ()) -> Self {
        mccfr::CfrGame::apply(self, LeducEdge::Raise)
    }

    fn standin((): ()) -> LeducEdge {
        LeducEdge::Raise
    }

    fn near((): ()) -> bool {
        false
    }
}
