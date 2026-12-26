//! Hyperparameters for Deep CFR traversal, memory, and network fitting.

/// Every Deep CFR knob: traversals `K` per epoch, reservoir capacity, network shape, and how each
/// fit runs. The defaults suit Kuhn-sized games, not the paper's poker benchmarks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DeepHyperParams {
    traversals: usize,
    capacity: usize,
    width: usize,
    depth: usize,
    steps: usize,
    batch: usize,
    rate: f64,
    warm: bool,
    strategy_steps: usize,
    strategy_batch: usize,
    strategy_rate: f64,
}

impl DeepHyperParams {
    /// Zero `traversals` is normalized to one so every epoch observes something. The strategy net
    /// fits like the advantage nets until [`Self::with_strategy_fitting`] says otherwise.
    pub fn new(
        traversals: usize,
        capacity: usize,
        width: usize,
        depth: usize,
        steps: usize,
        batch: usize,
        rate: f64,
    ) -> Self {
        Self {
            traversals: traversals.max(1),
            capacity,
            width,
            depth,
            steps,
            batch,
            rate,
            warm: false,
            strategy_steps: steps,
            strategy_batch: batch,
            strategy_rate: rate,
        }
    }

    /// Each refit continues from the last net's weights instead of fresh ones, unlike the paper.
    /// Fresh fits leave the sign of a near-zero regret to optimizer noise, so Kuhn's dominated
    /// `Q|Open Bet` keeps ~20% of the mass; warm fits hold it.
    #[must_use]
    pub fn with_warm(self, warm: bool) -> Self {
        Self { warm, ..self }
    }

    #[must_use]
    pub fn with_capacity(self, capacity: usize) -> Self {
        Self { capacity, ..self }
    }

    #[must_use]
    pub fn with_network(self, width: usize, depth: usize) -> Self {
        Self { width, depth, ..self }
    }

    #[must_use]
    pub fn with_fitting(self, steps: usize, batch: usize, rate: f64) -> Self {
        Self {
            steps,
            batch,
            rate,
            ..self
        }
    }

    /// The strategy net's own fit, which runs once rather than every epoch, so it can afford more.
    #[must_use]
    pub fn with_strategy_fitting(self, steps: usize, batch: usize, rate: f64) -> Self {
        Self {
            strategy_steps: steps,
            strategy_batch: batch,
            strategy_rate: rate,
            ..self
        }
    }

    /// External-sampling traversals `K` per epoch, all against the same frozen networks.
    pub fn traversals(&self) -> usize {
        self.traversals
    }

    /// Rows each reservoir keeps: every `M_V,p`, and `M_Π`.
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Units in each hidden layer.
    pub fn width(&self) -> usize {
        self.width
    }

    /// Hidden layers between the features and the outputs.
    pub fn depth(&self) -> usize {
        self.depth
    }

    /// Optimizer steps per advantage fit.
    pub fn steps(&self) -> usize {
        self.steps
    }

    /// Rows per advantage minibatch.
    pub fn batch(&self) -> usize {
        self.batch
    }

    /// `AdamW` learning rate for the advantage nets.
    pub fn rate(&self) -> f64 {
        self.rate
    }

    pub fn warm(&self) -> bool {
        self.warm
    }

    pub fn strategy_steps(&self) -> usize {
        self.strategy_steps
    }

    pub fn strategy_batch(&self) -> usize {
        self.strategy_batch
    }

    pub fn strategy_rate(&self) -> f64 {
        self.strategy_rate
    }
}

impl Default for DeepHyperParams {
    fn default() -> Self {
        Self::new(1 << 5, 1 << 16, 64, 2, 300, 512, 1e-3)
            .with_warm(true)
            .with_strategy_fitting(3000, 1 << 12, 1e-3)
    }
}

pokerkit::hyperparams!(DeepHyperParams);
