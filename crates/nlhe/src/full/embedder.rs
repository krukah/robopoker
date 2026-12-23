use crate::*;
use mccfr::*;
use neural::*;

/// [`FullInfo`]'s own [`Block`] as the input row; the full bet grid as outputs, at each edge's
/// [`NlheEdge::index`].
#[derive(Debug, Default, Clone, Copy)]
pub struct NlheEmbedder;

impl CfrSpec for NlheEmbedder {
    type F = FullInfo;
}

impl Embedder for NlheEmbedder {
    fn inputs(&self) -> usize {
        FullInfo::WIDTH
    }

    fn outputs(&self) -> usize {
        NlheEdge::CHOICES
    }

    fn features(&self, info: &FullInfo) -> Features {
        info.values().collect()
    }

    fn turn(&self, info: &FullInfo) -> NlheTurn {
        NlheTurn::from(info.public().turn())
    }

    fn index(&self, edge: &NlheEdge) -> usize {
        edge.index()
    }
}
