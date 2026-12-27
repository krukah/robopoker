use crate::*;
use candle_core::DType;
use candle_core::Result;
use candle_core::Tensor;
use candle_nn::AdamW;
use candle_nn::Optimizer;
use candle_nn::ParamsAdamW;
use candle_nn::VarBuilder;
use candle_nn::VarMap;
use mccfr::units::*;
use mccfr::*;
use rand::Rng;
use rand::SeedableRng;

/// Turns an [`Embedder`]'s samples into [`Fitted`] nets on a [`Backend`], and reads them back,
/// shaped and fit by [`DeepHyperParams`].
pub struct Trainer<X, B>
where
    X: Embedder,
    B: Backend,
{
    embedder: X,
    backend: B,
}

impl<X, B> Trainer<X, B>
where
    X: Embedder,
    B: Backend,
{
    pub fn new(embedder: X, backend: B) -> Self {
        Self { embedder, backend }
    }

    pub fn embedder(&self) -> &X {
        &self.embedder
    }

    fn backend(&self) -> &B {
        &self.backend
    }

    /// One forward pass for one infoset, read back at its legal edges.
    pub fn predict<A, H>(&self, net: &Fitted<A, H>, info: &InfoOf<X>) -> Result<Over<EdgeOf<X>, H>>
    where
        A: Architecture,
        H: Head,
    {
        let row = net
            .predict(
                &Tensor::from_iter(self.embedder().features(info), self.backend().device())?.unsqueeze(0)?,
                &Tensor::from_iter(
                    Mask::new(self.embedder(), info).into_iter().map(f32::from),
                    self.backend().device(),
                )?
                .unsqueeze(0)?,
            )?
            .squeeze(0)?
            .to_vec1::<f32>()?;
        Ok(info.menu().map(|e| Scored(e, row[self.embedder().index(&e)])).collect())
    }

    /// A net shaped by this embedder and [`DeepHyperParams`], with its parameters read from `path`.
    pub fn load<A, H>(&self, path: &std::path::Path) -> Result<Fitted<A, H>>
    where
        A: Architecture,
        H: Head,
    {
        self.fresh()?.load(path)
    }

    /// A net fit by `AdamW` on uniform minibatches of `rows`, or on all of them when they fit in one
    /// batch, to minimize [`MiniBatch::loss`]. Starts from `prior` only under [`DeepHyperParams::warm`].
    ///
    /// The rate decays to zero over the fit: at a constant rate Adam's last steps jitter the weights
    /// by about the rate, an error that does not shrink as regrets do. A [`Head::LINEAR`] net then
    /// answers through a readout solved exactly over every row ([`Fitted::solve`]).
    pub fn fit<A, H>(&self, rows: &Reservoir<Sample<X::F, H>>, prior: Option<Fitted<A, H>>) -> Result<Fitted<A, H>>
    where
        A: Architecture,
        H: Head,
    {
        let mut net = match prior.filter(|_| DeepHyperParams::get().warm()) {
            Some(net) => net,
            None => self.fresh()?,
        };
        let mut adam = AdamW::new(
            net.vars().all_vars(),
            ParamsAdamW {
                lr: H::rate(),
                weight_decay: 0.,
                ..Default::default()
            },
        )?;
        let rows = rows.iter().collect::<Vec<_>>();
        let mean = rows.iter().copied().map(Sample::weight).sum::<Utility>() / rows.len().max(1) as Utility;
        let mut rng = rand::rngs::SmallRng::seed_from_u64(rows.len() as u64);
        for step in 0..if rows.is_empty() { 0 } else { H::steps() } {
            adam.set_learning_rate(H::rate() * (1. - step as f64 / H::steps() as f64));
            let batch = if rows.len() > H::batch() {
                (0..H::batch())
                    .map(|_| rows[rng.random_range(0..rows.len())])
                    .collect::<Vec<_>>()
            } else {
                rows.clone()
            };
            adam.backward_step(&MiniBatch::new(self.embedder(), self.backend().device(), &batch, mean)?.loss(&net)?)?;
        }
        if H::LINEAR && !rows.is_empty() {
            rows.chunks(H::batch())
                .map(|chunk| MiniBatch::new(self.embedder(), self.backend().device(), chunk, mean)?.normal(&net))
                .reduce(|a, b| a?.merge(&b?))
                .expect("rows are not empty")
                .and_then(|normal| net.solve(&normal, self.backend()))?;
        }
        Ok(net)
    }

    fn fresh<A, H>(&self) -> Result<Fitted<A, H>>
    where
        A: Architecture,
        H: Head,
    {
        let vars = VarMap::new();
        A::build(
            VarBuilder::from_varmap(&vars, DType::F32, self.backend().device()),
            self.embedder().inputs(),
            self.embedder().outputs(),
        )
        .map(|net| Fitted::new(net, vars))
    }
}
