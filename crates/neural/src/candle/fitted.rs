use crate::*;
use candle_core::Module;
use candle_core::Result;
use candle_core::Tensor;
use candle_nn::Linear;
use candle_nn::VarMap;
use mccfr::*;

/// An [`Architecture`] read through one [`Head`], so a net's output meaning is fixed by its type.
/// Keeps the `VarMap` that owns its parameters, so it can be saved as safetensors; a solved
/// readout is not among them.
pub struct Fitted<A, H>
where
    A: Architecture,
    H: Head,
{
    net: A,
    vars: VarMap,
    solved: Option<Linear>,
    head: std::marker::PhantomData<H>,
}

pub type AdvantageNet<A> = Fitted<A, Regret>;
pub type StrategicNet<A> = Fitted<A, Policy>;

impl<A, H> Fitted<A, H>
where
    A: Architecture,
    H: Head,
{
    /// `vars` must hold every parameter of `net`.
    pub fn new(net: A, vars: VarMap) -> Self {
        Self {
            net,
            vars,
            solved: None,
            head: std::marker::PhantomData,
        }
    }

    pub fn vars(&self) -> &VarMap {
        &self.vars
    }

    fn vars_mut(&mut self) -> &mut VarMap {
        &mut self.vars
    }

    fn net(&self) -> &A {
        &self.net
    }

    fn solved(&self) -> Option<&Linear> {
        self.solved.as_ref()
    }

    fn solved_mut(&mut self) -> &mut Option<Linear> {
        &mut self.solved
    }

    /// The trained net, as the loss sees it. `mask` marks each row's legal outputs.
    pub fn forward(&self, x: &Tensor, mask: &Tensor) -> Result<Tensor> {
        self.net().forward(x).and_then(|logits| H::activate(&logits, mask))
    }

    /// What the net answers: [`Self::forward`], through the solved readout once there is one.
    pub fn predict(&self, x: &Tensor, mask: &Tensor) -> Result<Tensor> {
        match self.solved() {
            Some(readout) => self.net().features(x).and_then(|f| readout.forward(&f)),
            None => self.net().forward(x),
        }
        .and_then(|logits| H::activate(&logits, mask))
    }

    /// What the readout sees for each row of `x`.
    pub fn features(&self, x: &Tensor) -> Result<Tensor> {
        self.net().features(x)
    }

    /// Solves the readout by least squares on `normal`, for [`Self::predict`] only. The trained
    /// readout stays in the `VarMap`, so the next warm fit continues from it: writing the solution
    /// back let that fit's first full-rate steps erode the features the solution was tuned to.
    pub fn solve<B>(&mut self, normal: &Normal, algebra: &B) -> Result<()>
    where
        B: Algebra,
    {
        let (weight, bias) = normal.solve(self.net().readout(), algebra)?;
        *self.solved_mut() = Some(Linear::new(weight, Some(bias)));
        Ok(())
    }

    pub fn save(&self, path: &std::path::Path) -> Result<()> {
        self.vars().save(path)
    }

    /// Overwrites every parameter from `path`; fails if a name or shape differs.
    pub fn load(mut self, path: &std::path::Path) -> Result<Self> {
        self.vars_mut().load(path)?;
        Ok(self)
    }
}
