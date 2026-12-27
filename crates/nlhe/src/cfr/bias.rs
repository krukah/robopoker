use super::*;
use kicker::Edge;
use pokerkit::Probability;
use subgame::*;

/// How a player goes on past a horizon: as the blueprint does, or with one kind of action made
/// likelier. The four are Pluribus's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bias {
    Blueprint,
    Fold,
    Call,
    Raise,
}

impl Bias {
    pub const ALL: [Self; 4] = [Self::Blueprint, Self::Fold, Self::Call, Self::Raise];
    pub const COUNT: usize = Self::ALL.len();

    /// How much likelier it makes `edge`.
    pub fn tilt(self, edge: Edge) -> Probability {
        if self.favors(edge) { FrontierHyperParams::get().bias() } else { 1.0 }
    }

    fn favors(self, edge: Edge) -> bool {
        match self {
            Self::Blueprint => false,
            Self::Fold => edge.is_folded(),
            Self::Call => !edge.is_folded() && !edge.is_aggro(),
            Self::Raise => edge.is_aggro(),
        }
    }
}

impl From<Continuation> for Bias {
    fn from(pick: Continuation) -> Self {
        Self::ALL[pick.index()]
    }
}
