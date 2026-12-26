use crate::*;
use candle_core::D;
use candle_core::Result;
use candle_core::Tensor;
use candle_nn::ops;
use mccfr::*;

/// What a net's raw outputs mean: [`Regret`] reads them as advantages, [`Policy`] as a
/// distribution over each row's legal outputs.
pub trait Head: Meaning {
    /// Whether `activate` is the identity, so the loss is least squares in the readout and the
    /// readout has a closed form.
    const LINEAR: bool;

    fn activate(logits: &Tensor, mask: &Tensor) -> Result<Tensor>;
    /// This head's fit budget: an advantage net refits every epoch, the strategy net once.
    fn steps() -> usize;
    fn batch() -> usize;
    fn rate() -> f64;
}

impl Head for Regret {
    const LINEAR: bool = true;

    fn activate(logits: &Tensor, _: &Tensor) -> Result<Tensor> {
        Ok(logits.clone())
    }

    fn steps() -> usize {
        DeepHyperParams::get().steps()
    }

    fn batch() -> usize {
        DeepHyperParams::get().batch()
    }

    fn rate() -> f64 {
        DeepHyperParams::get().rate()
    }
}

impl Head for Policy {
    const LINEAR: bool = false;

    /// Softmax over the legal outputs only: illegal logits become `-∞`, so they get exactly zero mass.
    /// Not `softmax_last_dim`: that fused op has no backward pass, so the strategy net would never train.
    fn activate(logits: &Tensor, mask: &Tensor) -> Result<Tensor> {
        mask.ne(f32::default())?
            .where_cond(logits, &Tensor::full(f32::NEG_INFINITY, logits.shape(), logits.device())?)
            .and_then(|masked| ops::softmax(&masked, D::Minus1))
    }

    fn steps() -> usize {
        DeepHyperParams::get().strategy_steps()
    }

    fn batch() -> usize {
        DeepHyperParams::get().strategy_batch()
    }

    fn rate() -> f64 {
        DeepHyperParams::get().strategy_rate()
    }
}
