use crate::*;
use mccfr::*;

/// Strips the world tag: every world starts from the same blueprint.
pub struct WorldLens<I>(std::marker::PhantomData<I>);

impl<I> Lens for WorldLens<I>
where
    I: CfrInfo,
{
    type Outer = WorldInfo<I>;
    type Inner = I;

    fn info(info: WorldInfo<I>) -> I {
        I::join(info.public().inner(), info.secret())
    }

    fn edge(edge: EdgeOf<I>) -> Option<EdgeOf<I>> {
        Some(edge)
    }
}
