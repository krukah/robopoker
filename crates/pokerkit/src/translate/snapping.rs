use crate::translate::*;
use rand::Rng;

/// How a raise off the grid maps onto it. [`Translation`] names one at startup.
pub trait Snapping {
    fn anchor<A, P, R>(observed: Scalar<A>, lattice: &Lattice<A, P>, rng: &mut R) -> Anchor
    where
        A: Axis,
        R: Rng + ?Sized;
}

/// Deterministic L1 nearest.
#[derive(Debug, Clone, Copy)]
pub struct Snap;

/// Randomized pseudo-harmonic mapping (Ganzfried-Sandholm 2013).
#[derive(Debug, Clone, Copy)]
pub struct Harmonic;

/// Deterministic argmax of [`Harmonic`], for replay.
#[derive(Debug, Clone, Copy)]
pub struct Phargmax;

impl Snapping for Snap {
    fn anchor<A, P, R>(observed: Scalar<A>, lattice: &Lattice<A, P>, _: &mut R) -> Anchor
    where
        A: Axis,
        R: Rng + ?Sized,
    {
        lattice.snap(observed)
    }
}

impl Snapping for Harmonic {
    fn anchor<A, P, R>(observed: Scalar<A>, lattice: &Lattice<A, P>, rng: &mut R) -> Anchor
    where
        A: Axis,
        R: Rng + ?Sized,
    {
        lattice.harmonic(observed, rng)
    }
}

impl Snapping for Phargmax {
    fn anchor<A, P, R>(observed: Scalar<A>, lattice: &Lattice<A, P>, _: &mut R) -> Anchor
    where
        A: Axis,
        R: Rng + ?Sized,
    {
        lattice.phargmax(observed)
    }
}
