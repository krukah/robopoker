//! Direction-aware projections over [`Descent`] streams.
use crate::CfrEdge;
use crate::CfrTurn;
use crate::Descent;

/// Projections over any iterator of [`Descent`] pairs.
///
/// Everything here depends on the direction being downward from root, since sequence order is
/// what makes "trailing" and "current street" meaningful. For an [`Ascent`](crate::Ascent)
/// stream, collect + reverse + re-walk instead of reinterpreting pairs in place: the fencepost
/// shift across chance boundaries is silent and wrong.
pub trait Descents<T, E>
where
    Self: IntoIterator<Item = Descent<T, E>> + Sized,
    T: CfrTurn,
    E: CfrEdge,
{
    /// Trailing descents after the most recent chance boundary — a descent
    /// *anchored at* a chance turn, which is the street transition in NLHE.
    ///
    /// Empty if the sequence ends exactly at a chance descent; the full sequence
    /// if there are no chance anchors at all.
    fn current_street(self) -> Vec<E> {
        self.street().into_iter().map(|d| d.1).collect()
    }

    /// The descents [`Self::current_street`] keeps, turns included.
    fn street(self) -> Vec<Descent<T, E>> {
        let mut walk = self.into_iter().collect::<Vec<_>>();
        let start = walk.iter().rposition(|d| d.0.is_chance()).map_or(0, |i| i + 1);
        walk.split_off(start)
    }
}

impl<S, T, E> Descents<T, E> for S
where
    S: IntoIterator<Item = Descent<T, E>>,
    T: CfrTurn,
    E: CfrEdge,
{
}
