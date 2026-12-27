/// How long a solve may take over a decision, and how wide it works.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SubgameHyperParams {
    timeout_ms: u64,
    batch: usize,
}

impl SubgameHyperParams {
    pub fn new(timeout_ms: u64, batch: usize) -> Self {
        Self {
            timeout_ms,
            batch: batch.max(1),
        }
    }

    /// Time budget (ms) for real-time subgame solving per decision.
    pub fn timeout_ms(&self) -> u64 {
        self.timeout_ms
    }

    /// Trees grown in parallel against one strategy, then folded in together.
    pub fn batch(&self) -> usize {
        self.batch
    }
}

impl Default for SubgameHyperParams {
    fn default() -> Self {
        Self {
            // Time budget (ms) for real-time subgame solving per decision.
            timeout_ms: 5000,
            batch: 1 << 5,
        }
    }
}

mccfr::hyperparams!(SubgameHyperParams);
