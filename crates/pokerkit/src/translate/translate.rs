use crate::translate::*;
use rand::Rng;

/// How an opponent's off-tree raise maps onto the abstract tree. [`Translation`] names one at
/// startup.
pub trait Translate {
    /// What an off-grid move leaves behind: `!` under a [`Snapping`] policy, the move itself under
    /// [`Exact`].
    type Free<F>;

    /// Resolves `observed` against `lattice`. `free` is the off-grid value handed back when the
    /// policy declines to snap.
    fn resolve<A, P, F, R>(
        observed: Scalar<A>,
        lattice: &Lattice<A, P>,
        free: F,
        rng: &mut R,
    ) -> Translated<P, Self::Free<F>>
    where
        A: Axis,
        P: Copy,
        R: Rng + ?Sized;
}

/// Brown-style abstraction-free (Modicum 2018): snaps only a raise that lands on an anchor.
#[derive(Debug, Clone, Copy)]
pub struct Exact;

impl Translate for Exact {
    type Free<F> = F;

    fn resolve<A, P, F, R>(observed: Scalar<A>, lattice: &Lattice<A, P>, free: F, _: &mut R) -> Translated<P, F>
    where
        A: Axis,
        P: Copy,
        R: Rng + ?Sized,
    {
        match lattice.exact(observed) {
            Some(anchor) => Translated::Snap(*lattice.payload(anchor)),
            None => Translated::Free(free),
        }
    }
}

impl<T> Translate for T
where
    T: Snapping,
{
    type Free<F> = !;

    fn resolve<A, P, F, R>(observed: Scalar<A>, lattice: &Lattice<A, P>, _: F, rng: &mut R) -> Translated<P, !>
    where
        A: Axis,
        P: Copy,
        R: Rng + ?Sized,
    {
        Translated::Snap(*lattice.payload(T::anchor(observed, lattice, rng)))
    }
}
