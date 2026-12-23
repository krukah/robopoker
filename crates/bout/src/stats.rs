//! Sample statistics for a stream of per-hand results.

/// Mean, spread, and interval for one measured quantity over a run.
///
/// Rates are per 100 hands, the unit every poker result is quoted in.
pub struct Stats {
    hands: usize,
    total: f64,
    stddev: f64,
}

impl Stats {
    /// Summarize a sample. Fewer than two observations have no spread, so
    /// their interval is zero rather than undefined.
    pub fn of(sample: impl Iterator<Item = f64>) -> Self {
        let sample = sample.collect::<Vec<f64>>();
        let hands = sample.len();
        let total = sample.iter().sum::<f64>();
        let stddev = match hands {
            0 | 1 => 0.0,
            n => (sample.iter().map(|x| (x - total / Self::real(n)).powi(2)).sum::<f64>() / Self::real(n - 1)).sqrt(),
        };
        Self { hands, total, stddev }
    }

    /// Observations in the sample.
    pub fn hands(&self) -> usize {
        self.hands
    }

    /// Sum over the sample, in bb.
    pub fn total(&self) -> f64 {
        self.total
    }

    /// Mean rate in bb per 100 hands.
    pub fn rate(&self) -> f64 {
        match self.hands() {
            0 => 0.0,
            n => self.total() / Self::real(n) * 100.0,
        }
    }

    /// Sample standard deviation, in bb per hand.
    pub fn stddev(&self) -> f64 {
        self.stddev
    }

    /// Half-width of the 95% confidence interval on [`rate`](Stats::rate).
    pub fn confidence(&self) -> f64 {
        match self.hands() {
            0 => 0.0,
            n => 1.96 * self.stddev() / Self::real(n).sqrt() * 100.0,
        }
    }

    /// Lower bound of that interval — the pessimistic read, and the figure
    /// a leaderboard should rank on.
    pub fn lower(&self) -> f64 {
        self.rate() - self.confidence()
    }

    /// A hand count as a float for averaging.
    fn real(n: usize) -> f64 {
        n as f64
    }
}
