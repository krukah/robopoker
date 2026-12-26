//! [`Model`] — a hydrated blueprint behind its key type.
use std::time::Duration;

use deuce::Hole;
use deuce::Observation;
use kicker::*;
use mccfr::Posterior;
use nlhe::*;
use subgame::ByBucket;

use super::Solved;
use super::Tag;
use crate::Player;

/// Everything a server asks of a blueprint, without naming its [`Hindsight`]. Every
/// `Flagship<H>` is one; [`crate::Players::hydrate_blueprint`] picks `H` from `--lookback`.
pub trait Model: Send + Sync {
    /// The bot at `tag`'s cube cell, playing this blueprint.
    fn player(&'static self, tag: Tag) -> Box<dyn Player>;

    /// The abstraction bucket of an observation.
    fn abstraction(&self, obs: &Observation) -> Abstraction;

    /// See [`NlheSolver::strategies`].
    fn strategies(&self, recall: &Witness) -> Vec<Combo>;

    /// See [`NlheSolver::observations`].
    fn observations(&self, recall: &Witness, subject: NlheTurn) -> Posterior<Observation>;

    /// See [`NlheSolver::decisions`].
    fn decisions(&self, recall: &Witness, subject: NlheTurn) -> usize;

    /// A re-solve at the live decision.
    fn full(&self, recall: &Witness, deadline: Duration) -> Solved;
}

impl<H> Model for Flagship<H>
where
    H: Hindsight,
{
    fn player(&'static self, tag: Tag) -> Box<dyn Player> {
        Tag::zoo(tag, self)
    }

    fn abstraction(&self, obs: &Observation) -> Abstraction {
        self.encoder().abstraction(obs)
    }

    fn strategies(&self, recall: &Witness) -> Vec<Combo> {
        NlheSolver::strategies(self, recall)
    }

    fn observations(&self, recall: &Witness, subject: NlheTurn) -> Posterior<Observation> {
        NlheSolver::observations(self, recall, subject)
    }

    fn decisions(&self, recall: &Witness, subject: NlheTurn) -> usize {
        NlheSolver::decisions(self, recall, subject)
    }

    fn full(&self, recall: &Witness, deadline: Duration) -> Solved {
        let exact = self.exact::<ByBucket>(recall);
        Solved::run(
            self.adapt_full(&exact, recall),
            exact.lift(self.rooted(recall), Hole::from(recall.seen())),
            deadline,
        )
    }
}
