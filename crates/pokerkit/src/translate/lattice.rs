//! Validated, payload-carrying lattice on a typed scalar axis.

use std::marker::PhantomData;

use rand::Rng;

use super::*;

/// A non-empty, strictly ascending sequence of finite f64 anchors, each paired
/// with a payload `P`, tagged with its [`Axis`]. Storage is a single
/// `Box<[(f64, P)]>`, so co-indexing of scalars and payloads is structural
/// rather than an unwritten invariant. Construct via [`FromIterator`].
pub struct Lattice<A, P = ()>
where
    A: Axis,
{
    pairs: Box<[(f64, P)]>,
    axis: PhantomData<A>,
}

impl<A, P> std::fmt::Debug for Lattice<A, P>
where
    A: Axis,
    P: std::fmt::Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Lattice").field("pairs", &self.pairs()).finish()
    }
}

impl<A, P> Clone for Lattice<A, P>
where
    A: Axis,
    P: Clone,
{
    fn clone(&self) -> Self {
        Self {
            pairs: Box::from(self.pairs()),
            axis: PhantomData,
        }
    }
}

impl<A, P> FromIterator<(f64, P)> for Lattice<A, P>
where
    A: Axis,
{
    /// Construct from `(scalar, payload)` pairs. Sorts by scalar
    /// internally. Panics on empty input, non-finite scalars, or
    /// duplicate keys — these are developer errors, not user input.
    fn from_iter<I>(iter: I) -> Self
    where
        I: IntoIterator<Item = (f64, P)>,
    {
        let mut pairs = iter.into_iter().collect::<Vec<_>>();
        assert!(!pairs.is_empty(), "Lattice must be non-empty");
        assert!(pairs.iter().all(|(s, _)| s.is_finite()), "Lattice scalars must be finite");
        pairs.sort_by(|a, b| a.0.partial_cmp(&b.0).expect("finite scalar keys"));
        assert!(
            pairs.windows(2).all(|w| w[0].0 < w[1].0),
            "Lattice scalars must be strictly ascending (no duplicates)",
        );
        Self {
            pairs: pairs.into_boxed_slice(),
            axis: PhantomData,
        }
    }
}

impl<A> FromIterator<f64> for Lattice<A, ()>
where
    A: Axis,
{
    /// Construct a unit-payload lattice from bare scalars.
    fn from_iter<I>(iter: I) -> Self
    where
        I: IntoIterator<Item = f64>,
    {
        iter.into_iter().map(|s| (s, ())).collect()
    }
}

impl<A, P> Lattice<A, P>
where
    A: Axis,
{
    fn pairs(&self) -> &[(f64, P)] {
        &self.pairs
    }

    /// Anchor count. Always `>= 1`.
    pub fn len(&self) -> usize {
        self.pairs().len()
    }

    /// True iff the lattice has no anchors. Always `false` in practice
    /// (constructor guarantees `len >= 1`), exposed to satisfy clippy.
    pub fn is_empty(&self) -> bool {
        self.pairs().is_empty()
    }

    /// Iterator over scalars in ascending order.
    pub fn scalars(&self) -> impl ExactSizeIterator<Item = f64> + '_ {
        self.pairs().iter().map(|(s, _)| *s)
    }

    /// Payload at the given anchor.
    pub fn payload(&self, anchor: Anchor) -> &P {
        &self.pairs()[anchor.idx()].1
    }

    /// Locate bracketing anchors `(lo, hi)` for `observed`. Returns
    /// `Bracket(a, a)` when clamped at an extreme, `Bracket(lo, hi)`
    /// with distinct indices when `observed` is strictly between two
    /// anchors.
    pub fn bracket(&self, observed: Scalar<A>) -> Bracket {
        let x = observed.value();
        let i = self.pairs().len() - 1;
        if x <= self.pairs()[0].0 {
            Bracket::new(Anchor::new(0), Anchor::new(0))
        } else if x >= self.pairs()[i].0 {
            Bracket::new(Anchor::new(i), Anchor::new(i))
        } else {
            Bracket::from(self.pairs().partition_point(|(s, _)| *s < x))
        }
    }
}

// Snap-family algorithms return `Anchor` directly, always on-grid. `exact`
// returns `None` off-grid, which `resolve` lifts to `Translated::Free`.

impl<A, P> Lattice<A, P>
where
    A: Axis,
{
    pub fn snap(&self, observed: Scalar<A>) -> Anchor {
        let x = observed.value();
        let i = self
            .scalars()
            .enumerate()
            .min_by(|(_, a), (_, b)| (a - x).abs().partial_cmp(&(b - x).abs()).expect("finite anchors"))
            .map(|(i, _)| i)
            .expect("non-empty lattice");
        Anchor::new(i)
    }

    /// Pseudo-harmonic conditional probability of the lower anchor for observation `x`
    /// bracketed by `(lo, hi)`. Encodes the Ganzfried-Sandholm 2013 formula `p = (B-x)(1+A) /
    /// (B-A)(1+x)`.
    ///
    /// The `(1+x)` term assumes the axis is non-negative — see [`Axis`]. The `lo != hi`
    /// precondition is asserted; callers must check `Bracket::is_clamped` first.
    pub fn pharmonic(&self, bracket: Bracket, observed: Scalar<A>) -> f64 {
        if bracket.is_clamped() {
            unreachable!("pharmonic requires distinct bracketing anchors")
        }
        let a = self.pairs()[bracket.lo().idx()].0;
        let b = self.pairs()[bracket.hi().idx()].0;
        let x = observed.value();
        ((b - x) * (1.0 + a)) / ((b - a) * (1.0 + x))
    }

    pub fn harmonic<R>(&self, observed: Scalar<A>, rng: &mut R) -> Anchor
    where
        R: Rng + ?Sized,
    {
        let bracket = self.bracket(observed);
        if bracket.is_clamped() || rng.random::<f64>() < self.pharmonic(bracket, observed) {
            bracket.lo()
        } else {
            bracket.hi()
        }
    }

    pub fn phargmax(&self, observed: Scalar<A>) -> Anchor {
        let bracket = self.bracket(observed);
        if bracket.is_clamped() || self.pharmonic(bracket, observed) >= 0.5 {
            bracket.lo()
        } else {
            bracket.hi()
        }
    }

    /// Exact-hit lookup for Brown-style abstraction-free translation: `Some(anchor)` iff
    /// `observed` falls within the relative
    /// [`EXACT_SNAP_TOLERANCE`](crate::EXACT_SNAP_TOLERANCE) of an anchor scalar (anchors and
    /// observations are both rational bet ratios), else `None`.
    pub fn exact(&self, observed: Scalar<A>) -> Option<Anchor> {
        let x = observed.value();
        self.scalars()
            .position(|a| (a - x).abs() <= crate::EXACT_SNAP_TOLERANCE * a.abs().max(1.0))
            .map(Anchor::new)
    }
}
