use crate::*;
use std::time::Duration;

/// How long each beat of a hand lasts, in milliseconds, resolved from the
/// [`Timer`] a player chose. Engine and client both read it: a duration they
/// disagree about is a ring counting down to a deadline already passed. The
/// fields a newer room adds default when read from an older one, so either
/// side may lead a deploy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Pacing {
    hole: u64,
    board: u64,
    reveal: u64,
    results: u64,
    #[serde(default)]
    decision: Option<u64>,
    #[serde(default)]
    bank: u64,
    #[serde(default)]
    manual: bool,
    think: (u64, u64),
}

impl From<Timer> for Pacing {
    fn from(timer: Timer) -> Self {
        let tempo = timer.tempo();
        Self {
            hole: tempo.scale(PACE_DEAL_HOLE),
            board: tempo.scale(PACE_DEAL_BOARD),
            reveal: tempo.scale(PACE_SHOWDOWN),
            results: tempo.scale(PACE_RESULTS),
            decision: timer.window().millis(),
            bank: timer.bank().millis(),
            manual: timer.advance() == Advance::Manual,
            think: (tempo.scale(PACE_BOT_THINK_MIN), tempo.scale(PACE_BOT_THINK_MAX)),
        }
    }
}

impl Default for Pacing {
    fn default() -> Self {
        Self::from(Timer::default())
    }
}

impl Pacing {
    fn hole_ms(self) -> u64 {
        self.hole
    }

    fn board_ms(self) -> u64 {
        self.board
    }

    fn reveal_ms(self) -> u64 {
        self.reveal
    }

    fn results_ms(self) -> u64 {
        self.results
    }

    fn decision_ms(self) -> Option<u64> {
        self.decision
    }

    fn bank_ms(self) -> u64 {
        self.bank
    }

    fn span(self) -> (u64, u64) {
        self.think
    }

    pub fn hole(self) -> Duration {
        Duration::from_millis(self.hole_ms())
    }

    pub fn board(self) -> Duration {
        Duration::from_millis(self.board_ms())
    }

    pub fn reveal(self) -> Duration {
        Duration::from_millis(self.reveal_ms())
    }

    pub fn results(self) -> Duration {
        Duration::from_millis(self.results_ms())
    }

    /// A player's window per decision, or `None` when their clock is off.
    pub fn decision(self) -> Option<Duration> {
        self.decision_ms().map(Duration::from_millis)
    }

    /// The most time bank a player may hold.
    pub fn bank(self) -> Duration {
        Duration::from_millis(self.bank_ms())
    }

    /// What every hand dealt puts back into the bank.
    pub fn refill(self) -> Duration {
        self.bank() / 10
    }

    /// Whether the next hand waits to be asked for.
    pub fn manual(self) -> bool {
        self.manual
    }

    /// How long a bot appears to think, drawn fresh for each decision.
    ///
    /// Uniform over the range and independent of the decision: a constant
    /// reads as a metronome, and anything correlated with the hand is a
    /// tell.
    pub fn think(self) -> Duration {
        Duration::from_millis(rand::random_range(self.span().0..=self.span().1))
    }

    /// A beat as whole seconds, rounded up, for a countdown ring. Reading
    /// zero while the table is still waiting is worse than reading one.
    pub fn seconds(beat: Duration) -> u8 {
        beat.as_millis().div_ceil(1000) as u8
    }
}
