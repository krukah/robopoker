use candle_core::Result;
use candle_core::Tensor;

/// Dense linear algebra that candle lacks. Keeps a solver crate out of everything but its impl,
/// so a [`Backend`](crate::Backend) on an accelerator can solve on its own device.
pub trait Algebra: Send + Sync {
    /// `x` with `a · x = b`, for a symmetric positive definite `a` of shape `[d, d]` and `b` of
    /// shape `[d]`, both `f64`. Fails when `a` is not positive definite.
    fn solve(&self, a: &Tensor, b: &Tensor) -> Result<Tensor>;
}
