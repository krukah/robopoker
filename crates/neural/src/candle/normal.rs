use crate::*;
use candle_core::DType;
use candle_core::Result;
use candle_core::Tensor;
use candle_nn::Linear;

/// The normal equations of a readout's weighted least squares, one system per output: `gram`
/// is `[outputs, d, d]` and `moment` is `[outputs, d]`, where `d` counts the features plus a bias.
/// Sums over minibatches, so the whole memory never sits in one tensor.
pub struct Normal {
    gram: Tensor,
    moment: Tensor,
}

impl Normal {
    /// Ridge strength, as a fraction of the mean diagonal of each output's `gram`.
    const RIDGE: f64 = 1e-4;

    /// `features` is `[n, width]`; `y` and `weight` are `[n, outputs]`, with `weight` zero wherever
    /// a row cannot play that output.
    pub fn new(features: &Tensor, y: &Tensor, weight: &Tensor) -> Result<Self> {
        let phi = Tensor::cat(&[features, &features.narrow(1, 0, 1)?.ones_like()?], 1)?.to_dtype(DType::F64)?;
        let y = y.to_dtype(DType::F64)?;
        let weight = weight.to_dtype(DType::F64)?;
        let (gram, moment) = (0..y.dim(1)?)
            .map(|o| {
                let scaled = phi.broadcast_mul(&weight.narrow(1, o, 1)?)?.t()?;
                Ok((scaled.matmul(&phi)?, scaled.matmul(&y.narrow(1, o, 1)?)?.squeeze(1)?))
            })
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .unzip::<_, _, Vec<_>, Vec<_>>();
        Ok(Self {
            gram: Tensor::stack(&gram, 0)?,
            moment: Tensor::stack(&moment, 0)?,
        })
    }

    fn gram(&self) -> &Tensor {
        &self.gram
    }

    fn moment(&self) -> &Tensor {
        &self.moment
    }

    pub fn merge(self, other: &Self) -> Result<Self> {
        Ok(Self {
            gram: self.gram().add(other.gram())?,
            moment: self.moment().add(other.moment())?,
        })
    }

    /// The solved readout's weight `[outputs, width]` and bias `[outputs]`, in `f32`. The ridge
    /// pulls toward `prior`, the trained readout, so directions the features never span keep its
    /// values, and an output no row can play keeps its row outright.
    pub fn solve<B>(&self, prior: &Linear, algebra: &B) -> Result<(Tensor, Tensor)>
    where
        B: Algebra,
    {
        let bias = prior.bias().expect("a readout has a bias");
        let prior = Tensor::cat(&[prior.weight(), &bias.unsqueeze(1)?], 1)?.to_dtype(DType::F64)?;
        let (outputs, d) = prior.dims2()?;
        let eye = Tensor::eye(d, DType::F64, prior.device())?;
        let rows = (0..outputs)
            .map(|o| {
                let gram = self.gram().get(o)?;
                let ridge = Self::RIDGE * gram.mul(&eye)?.sum_all()?.to_scalar::<f64>()? / d as f64;
                if ridge > 0. {
                    algebra.solve(
                        &gram.add(&eye.affine(ridge, 0.)?)?,
                        &self.moment().get(o)?.add(&prior.get(o)?.affine(ridge, 0.)?)?,
                    )
                } else {
                    prior.get(o)
                }
            })
            .collect::<Result<Vec<_>>>()?;
        let solved = Tensor::stack(&rows, 0)?.to_dtype(DType::F32)?;
        Ok((solved.narrow(1, 0, d - 1)?.contiguous()?, solved.narrow(1, d - 1, 1)?.squeeze(1)?.contiguous()?))
    }
}
