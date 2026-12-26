use crate::Lens;
use mccfr::*;

/// Two lenses in a row, the outer wrapper's first.
pub struct Through<A, B>(std::marker::PhantomData<fn() -> A>, std::marker::PhantomData<fn() -> B>);

impl<A, B> Lens for Through<A, B>
where
    A: Lens,
    B: Lens<Outer = A::Inner>,
{
    type Outer = A::Outer;
    type Inner = B::Inner;

    fn info(info: Self::Outer) -> Self::Inner {
        B::info(A::info(info))
    }

    fn edge(edge: EdgeOf<Self::Outer>) -> Option<EdgeOf<Self::Inner>> {
        A::edge(edge).and_then(B::edge)
    }
}
