use crate::*;

/// A node one step down, beside the edge that leads to it. See [`Node::children`].
#[derive(Clone, Copy)]
pub struct Child<'tree, F>(pub &'tree EdgeOf<F>, pub Node<'tree, F>)
where
    F: CfrInfo;
