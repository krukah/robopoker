use crate::*;

type MoveOf<T> = <<T as Approximation>::R as Rules>::Move;
type TurnOf<T> = <<T as Approximation>::R as Rules>::Turn;

/// An edge quotient over [`Rules`]: many exact moves coarsen to one edge, and every edge refines
/// back to one move. Law: `refine(r, coarsen(r, past, refine(r, e))) == refine(r, e)`. The edge read
/// back is another where two refine alike.
///
/// History stays in the tree, not in the state. `past` yields the path's abstract edges nearest
/// first, the order a [`Node`] walks upward in.
pub trait Approximation {
    type R: Rules;
    type E: CfrEdge;

    fn coarsen<P>(r: &Self::R, past: P, m: MoveOf<Self>) -> Self::E
    where
        P: IntoIterator<Item = Self::E>;

    /// At a chance edge, samples the outcome.
    fn refine(r: &Self::R, e: Self::E) -> MoveOf<Self>;

    /// The descents of an exact move list played from `root`.
    fn descents<I>(root: Self::R, moves: I) -> impl Iterator<Item = Descent<TurnOf<Self>, Self::E>>
    where
        I: IntoIterator<Item = MoveOf<Self>>,
    {
        let mut past = smallvec::SmallVec::<[Self::E; 16]>::new();
        moves.into_iter().scan(root, move |r, m| {
            let descent = Descent(r.turn(), Self::coarsen(r, past.iter().rev().copied(), m));
            past.push(descent.1);
            *r = r.apply(m);
            Some(descent)
        })
    }
}
