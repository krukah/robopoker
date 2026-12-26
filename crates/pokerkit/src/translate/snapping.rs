use crate::translate::*;
use rand::Rng;

/// A [`Translate`] that always lands on the grid.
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

/// [`Exact`] on the grid and [`Harmonic`] off it: how a line reads where search does not nest.
#[derive(Debug, Clone, Copy)]
pub struct Hybrid;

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

impl Snapping for Hybrid {
    fn anchor<A, P, R>(observed: Scalar<A>, lattice: &Lattice<A, P>, rng: &mut R) -> Anchor
    where
        A: Axis,
        R: Rng + ?Sized,
    {
        lattice
            .exact(observed)
            .unwrap_or_else(|| lattice.harmonic(observed, rng))
    }
}
