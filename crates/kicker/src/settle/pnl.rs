use super::*;
use pokerkit::Chips;

/// Public profit/loss information.
///
/// Tracks chips risked and won without revealing hole cards. This is the
/// information visible to all players at showdown before cards are revealed.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PnL {
    reward: Chips,
    risked: Chips,
    status: State,
}

impl PnL {
    /// Creates a `PnL` with initial values.
    #[must_use]
    pub fn new(reward: Chips, risked: Chips, status: State) -> Self {
        Self { reward, risked, status }
    }
    /// Adds chips to reward.
    pub fn add(&mut self, amount: Chips) {
        *self.reward_mut() += amount;
    }
    /// Net profit (can be negative for losses).
    #[must_use]
    pub fn won(&self) -> Chips {
        self.reward() - self.risked()
    }
    /// Total chips received from pot.
    #[must_use]
    pub fn reward(&self) -> Chips {
        self.reward
    }

    fn reward_mut(&mut self) -> &mut Chips {
        &mut self.reward
    }
    /// Total chips committed to pot.
    #[must_use]
    pub fn risked(&self) -> Chips {
        self.risked
    }
    /// Final betting state.
    #[must_use]
    pub fn status(&self) -> State {
        self.status
    }
}

impl std::fmt::Display for PnL {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{:+}", self.won())
    }
}
