use crate::*;
use mccfr::*;
use pokerkit::*;

/// Both Deep CFR networks as [`Architecture`]s on a [`Backend`], over an [`Embedder`]: one advantage net per player, refit
/// from scratch on its memory every time that player walks, and one strategy net fit at the end.
pub struct CfrNet<X, A = MLP, B = CPU>
where
    A: Architecture,
    B: Backend,
    X: Embedder,
{
    trainer: Trainer<X, B>,
    memories: Memories<X::F>,
    advantages: FxHashMap<TurnOf<X>, AdvantageNet<A>>,
    strategies: Option<StrategicNet<A>>,
}

impl<X, A, B> CfrSpec for CfrNet<X, A, B>
where
    X: Embedder,
    A: Architecture,
    B: Backend,
{
    type F = X::F;
}

impl<X, A, B> RegretNet for CfrNet<X, A, B>
where
    X: Embedder,
    A: Architecture,
    B: Backend,
{
    fn est_regret(&self, info: &InfoOf<Self>) -> Over<EdgeOf<Self>, Regret> {
        match self.advantages().get(&self.trainer().embedder().turn(info)) {
            Some(net) => self.trainer().predict(net, info).expect("advantage forward pass"),
            None => info.menu().map(|e| Scored(e, 0.)).collect(),
        }
    }

    fn see_regret(&mut self, walker: TurnOf<Self>, sample: Sample<Self::F, Regret>) {
        self.memories_mut().see_regret(walker, sample);
    }

    fn fit_regret(&mut self, walker: TurnOf<Self>) {
        let Self {
            trainer,
            memories,
            advantages,
            ..
        } = self;
        if let Some(rows) = memories.advantages(&walker) {
            let net = trainer.fit(rows, advantages.remove(&walker)).expect("advantage fit");
            advantages.insert(walker, net);
        }
    }
}

impl<X, A, B> StrategyNet for CfrNet<X, A, B>
where
    X: Embedder,
    A: Architecture,
    B: Backend,
{
    fn est_strategy(&self, info: &InfoOf<Self>) -> Over<EdgeOf<Self>, Policy> {
        if let Some(net) = self.strategies() {
            self.trainer().predict(net, info).expect("strategy forward pass")
        } else {
            let n = info.public().count() as Probability;
            info.menu().map(|e| Scored(e, 1. / n)).collect()
        }
    }

    fn see_strategy(&mut self, sample: Sample<Self::F, Policy>) {
        self.memories_mut().see_strategy(sample);
    }

    fn fit_strategy(&mut self) {
        let Self {
            trainer,
            memories,
            strategies,
            ..
        } = self;
        *strategies = Some(
            trainer
                .fit(memories.strategies(), strategies.take())
                .expect("strategy fit"),
        );
    }
}

impl<X, A, B> Default for CfrNet<X, A, B>
where
    X: Embedder + Default,
    A: Architecture,
    B: Backend + Default,
{
    fn default() -> Self {
        Self::new(X::default(), B::default())
    }
}

impl<X, A, B> CfrNet<X, A, B>
where
    X: Embedder,
    A: Architecture,
    B: Backend,
{
    pub fn new(embedder: X, backend: B) -> Self {
        Self {
            memories: Memories::new(DeepHyperParams::get().capacity()),
            trainer: Trainer::new(embedder, backend),
            advantages: FxHashMap::default(),
            strategies: None,
        }
    }

    fn trainer(&self) -> &Trainer<X, B> {
        &self.trainer
    }

    fn memories_mut(&mut self) -> &mut Memories<X::F> {
        &mut self.memories
    }

    fn advantages(&self) -> &FxHashMap<TurnOf<X>, AdvantageNet<A>> {
        &self.advantages
    }

    fn strategies(&self) -> Option<&StrategicNet<A>> {
        self.strategies.as_ref()
    }

    /// Advantage nets refit from memory every epoch, so only the strategy net is saved.
    const STRATEGY: &'static str = "strategy.safetensors";

    /// Writes the fitted strategy net into `dir`; fails before the first `fit_strategy`.
    pub fn save(&self, dir: &std::path::Path) -> candle_core::Result<()> {
        std::fs::create_dir_all(dir)?;
        self.strategies()
            .ok_or_else(|| candle_core::Error::Msg("no strategy net to save".into()))
            .and_then(|net| net.save(&dir.join(Self::STRATEGY)))
    }

    /// A net that plays the strategy saved in `dir`, with empty memories. The shape comes from
    /// `embedder` and [`DeepHyperParams`], which must match the run that saved it.
    pub fn load(embedder: X, backend: B, dir: &std::path::Path) -> candle_core::Result<Self> {
        let net = Self::new(embedder, backend);
        Ok(Self {
            strategies: Some(net.trainer().load(&dir.join(Self::STRATEGY))?),
            ..net
        })
    }
}
