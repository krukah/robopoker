use crate::*;
use mccfr::*;

/// A [`DeepSolver`] for any game: an encoder, a pair of networks, and a sampling scheme.
pub struct DeepCfr<N, P, S>
where
    N: Encoding,
    P: RegretNet<F = N::F> + StrategyNet,
    S: SamplingScheme,
{
    encoder: N,
    profile: DeepProfile<P>,
    sampling: std::marker::PhantomData<fn() -> S>,
}

impl<N, P, S> CfrSpec for DeepCfr<N, P, S>
where
    N: Encoding + Send + Sync,
    P: RegretNet<F = N::F> + StrategyNet + Send + Sync,
    S: SamplingScheme,
{
    type F = N::F;
}

impl<N, P, S> Grower for DeepCfr<N, P, S>
where
    N: Encoding + Send + Sync,
    P: RegretNet<F = N::F> + StrategyNet + Send + Sync,
    S: SamplingScheme,
    GameOf<N>: Rooted,
{
    type N = N;
    type P = DeepProfile<P>;
    type S = S;

    fn encoder(&self) -> &N {
        &self.encoder
    }

    fn profile(&self) -> &DeepProfile<P> {
        &self.profile
    }

    fn root(&self, _: usize) -> GameOf<Self> {
        Rooted::root()
    }
}

impl<N, P, S> DeepSolver for DeepCfr<N, P, S>
where
    N: Encoding + Send + Sync,
    P: RegretNet<F = N::F> + StrategyNet + Send + Sync,
    S: SamplingScheme,
    GameOf<N>: Rooted,
{
    type Net = P;

    fn profile_mut(&mut self) -> &mut DeepProfile<P> {
        &mut self.profile
    }
}

impl<N, P, S> Default for DeepCfr<N, P, S>
where
    N: Encoding + Default,
    P: RegretNet<F = N::F> + StrategyNet + Default,
    S: SamplingScheme,
{
    fn default() -> Self {
        Self::new(N::default(), P::default())
    }
}

impl<N, P, S> DeepCfr<N, P, S>
where
    N: Encoding,
    P: RegretNet<F = N::F> + StrategyNet,
    S: SamplingScheme,
{
    pub fn new(encoder: N, net: P) -> Self {
        Self {
            encoder,
            profile: DeepProfile::new(net),
            sampling: std::marker::PhantomData,
        }
    }
}
