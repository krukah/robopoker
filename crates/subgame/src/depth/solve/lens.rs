use crate::*;
use mccfr::*;

/// Strips the frontier phase. The blueprint never picked a continuation.
pub struct DepthLens<I, const D: usize>(std::marker::PhantomData<I>);

impl<I, const D: usize> Lens for DepthLens<I, D>
where
    I: CfrInfo,
{
    type Outer = DepthInfo<I, D>;
    type Inner = I;

    fn info(info: DepthInfo<I, D>) -> I {
        I::join(info.public().inner(), info.secret())
    }

    fn edge(edge: EdgeOf<DepthInfo<I, D>>) -> Option<EdgeOf<I>> {
        edge.game()
    }
}
