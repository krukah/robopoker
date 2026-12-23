use crate::*;
use std::time::Duration;

/// How long each paced beat of a hand lasts, in milliseconds.
///
/// One [`Tempo`] scales the set; `decision` is unscaled, being the
/// player's clock rather than the table's. It sits above both the engine
/// that paces by it and the client that draws it: a duration those two
/// disagree about is a ring counting down to a deadline already passed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Pacing {
    hole: u64,
    board: u64,
    reveal: u64,
    results: u64,
    decision: u64,
    think: (u64, u64),
}

impl From<Tempo> for Pacing {
    fn from(tempo: Tempo) -> Self {
        Self {
            hole: tempo.scale(PACE_DEAL_HOLE),
            board: tempo.scale(PACE_DEAL_BOARD),
            reveal: tempo.scale(PACE_SHOWDOWN),
            results: tempo.scale(PACE_RESULTS),
            decision: PACE_DECISION,
            think: (tempo.scale(PACE_BOT_THINK_MIN), tempo.scale(PACE_BOT_THINK_MAX)),
        }
    }
}

impl Default for Pacing {
    fn default() -> Self {
        Self::from(Tempo::default())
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

    fn decision_ms(self) -> u64 {
        self.decision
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

    pub fn decision(self) -> Duration {
        Duration::from_millis(self.decision_ms())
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
