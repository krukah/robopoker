use crate::*;
use candle_core::Device;

/// Where a [`CfrNet`](crate::CfrNet) runs: every parameter and tensor lives on `device`, and its
/// [`Algebra`] solves the readout's normal equations.
pub trait Backend: Algebra {
    fn device(&self) -> &Device;
}
