use candle_core::Module;
use candle_core::Result;
use candle_core::Tensor;
use candle_nn::Linear;
use candle_nn::VarBuilder;

/// What a [`CfrNet`](crate::CfrNet) fits: a module from `inputs` features to `outputs` values.
/// Every parameter must come from `vb`, so each fit starts from a fresh `VarMap`.
/// `forward` must be `readout` applied to `features`, so a least-squares fit can solve the readout.
pub trait Architecture: Module + Send + Sync + Sized {
    fn build(vb: VarBuilder, inputs: usize, outputs: usize) -> Result<Self>;
    /// Everything before the readout: what the last layer sees.
    fn features(&self, x: &Tensor) -> Result<Tensor>;
    /// The last layer: linear from `features` onto the outputs.
    fn readout(&self) -> &Linear;
}
