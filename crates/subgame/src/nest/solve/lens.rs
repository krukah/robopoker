use crate::*;
use mccfr::*;

/// Strips the nest tag. The blueprint never took the off-tree action, and knows it as its
/// [`Augmentable::standin`].
pub struct NestLens<I>(std::marker::PhantomData<I>);

impl<I> Lens for NestLens<I>
where
    I: CfrInfo,
    GameOf<I>: Augmentable,
{
    type Outer = NestInfo<I, OffOf<I>>;
    type Inner = I;

    fn info(info: Self::Outer) -> I {
        I::join(info.public().inner(), info.secret())
    }

    fn edge(edge: EdgeOf<Self::Outer>) -> Option<EdgeOf<I>> {
        Some(edge.canonical::<GameOf<I>>())
    }
}
