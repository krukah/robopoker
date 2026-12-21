//! Complete-information game history for **training time**, the god's-view counterpart to
//! [`Witness`].
//!
//! CFR traversal knows both players' cards, but strategies are indexed only by `NlheInfo`
//! (public edges + private bucket). `Perfect` stores the complete root state needed for reach
//! probabilities and counterfactual values.
use super::*;
use deuce::*;

/// Complete game history with both players' cards known.
#[derive(Debug, Clone)]
pub struct Perfect {
    root: Game,
    actions: Vec<Action>,
}

impl From<(&Witness, Hole)> for Perfect {
    /// Creates history from witness with assumed opponent hole; hero is
    /// derived from `witness.turn()`.
    fn from((witness, hole): (&Witness, Hole)) -> Self {
        debug_assert_eq!(witness.base().n(), 2);
        let preblind = witness.base().fix(witness.turn(), hole);
        let root = Game::blinds().into_iter().fold(preblind, |mut g, a| g.consume(a));
        Self {
            root,
            actions: witness.actions().to_vec(),
        }
    }
}

impl Recall for Perfect {
    fn root(&self) -> Game {
        self.root
    }

    fn actions(&self) -> &[Action] {
        &self.actions
    }
}
