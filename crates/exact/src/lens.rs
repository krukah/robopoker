use crate::*;
use mccfr::*;
use subgame::*;

/// Reads each exact info set at its bucket.
pub struct ExactLens<I, Fine>(std::marker::PhantomData<(I, Fine)>);

impl<I, Fine> Lens for ExactLens<I, Fine>
where
    I: CfrInfo,
    Fine: Label,
{
    type Outer = ExactInfo<I, Fine>;
    type Inner = I;

    fn info(info: ExactInfo<I, Fine>) -> I {
        I::join(info.public(), info.secret().coarse())
    }

    fn edge(edge: EdgeOf<I>) -> Option<EdgeOf<I>> {
        Some(edge)
    }
}
