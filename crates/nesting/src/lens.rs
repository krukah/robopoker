use crate::*;
use mccfr::*;
use subgame::*;

/// Reads each nested info set as the blueprint knows it, where the off-tree action was its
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
        I::join(info.public().told(), info.secret())
    }

    fn edge(edge: EdgeOf<Self::Outer>) -> Option<EdgeOf<I>> {
        Some(edge.canonical::<GameOf<I>>())
    }
}
