use crate::*;
use candle_core::Device;
use candle_core::Result;
use candle_core::Tensor;
use faer::prelude::Solve;

#[derive(Debug, Clone)]
pub struct CPU(Device);

impl Backend for CPU {
    fn device(&self) -> &Device {
        &self.0
    }
}

impl Algebra for CPU {
    /// A Cholesky solve in faer.
    fn solve(&self, a: &Tensor, b: &Tensor) -> Result<Tensor> {
        let a = a.to_vec2::<f64>()?;
        let b = b.to_vec1::<f64>()?;
        let x = faer::Mat::from_fn(a.len(), a.len(), |i, j| a[i][j])
            .llt(faer::Side::Lower)
            .map_err(|e| candle_core::Error::Msg(format!("readout normal equations: {e:?}")))?
            .solve(faer::Mat::from_fn(b.len(), 1, |i, _| b[i]));
        Tensor::from_iter((0..x.nrows()).map(|i| x[(i, 0)]), &self.0)
    }
}

impl Default for CPU {
    fn default() -> Self {
        Self(Device::Cpu)
    }
}
