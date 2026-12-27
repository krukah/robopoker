//! [`Model`] — a hydrated blueprint behind its key type.
use std::collections::BTreeMap;
use std::time::Duration;

use deuce::Hole;
use deuce::Observation;
use deuce::Street;
use exact::ByBucket;
use kicker::*;
use mccfr::Diary;
use mccfr::Posterior;
use mccfr::Profile;
use mccfr::Scored;
use nlhe::*;
use pokerkit::Probability;
use subgame::Seed;

use super::Responder;
use super::Solved;
use crate::Player;

/// Everything a server asks of a blueprint, without naming its [`Hindsight`]. Every
/// `Flagship<H>` is one; [`crate::Players::hydrate_blueprint`] picks `H` from `--lookback`.
pub trait Model: Send + Sync {
    /// The player who wins the most off this blueprint, one decision at a time, from the street
    /// `from` on: see [`Responder`].
    fn responder(&'static self, from: Street) -> Box<dyn Player>;

    /// What the blueprint plays here.
    fn policy(&self, recall: &Witness) -> BTreeMap<Edge, Probability>;
    /// The abstraction bucket of an observation.
    fn abstraction(&self, obs: &Observation) -> Abstraction;

    /// See [`NlheSolver::strategies`].
    fn strategies(&self, recall: &Witness) -> Vec<Combo>;

    /// See [`NlheSolver::observations`].
    fn observations(&self, recall: &Witness, subject: NlheTurn) -> Posterior<Observation>;

    /// See [`NlheSolver::decisions`].
    fn decisions(&self, recall: &Witness, subject: NlheTurn) -> usize;

    /// The one way a live decision is re-solved: see [`NlheEncoder::live`]. `None` if the deadline
    /// passed before any tree got to it.
    fn solve(&self, diary: &Diary<Hole>, recall: &Witness, seed: Seed, deadline: Duration) -> Option<Solved>;
}

impl<H> Model for Flagship<H>
where
    H: Hindsight,
{
    fn responder(&'static self, from: Street) -> Box<dyn Player> {
        Box::new(Responder::new(self, from))
    }

    fn policy(&self, recall: &Witness) -> BTreeMap<Edge, Probability> {
        self.profile()
            .averaged_strategy(&self.key(recall))
            .into_iter()
            .filter(|Scored(edge, _)| edge.is_choice())
            .map(|Scored(edge, p)| (recall.reply(Edge::from(edge)), p))
            .collect()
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

    fn solve(&self, diary: &Diary<Hole>, recall: &Witness, seed: Seed, deadline: Duration) -> Option<Solved> {
        Solved::live::<_, ByBucket>(self, diary, recall, seed, deadline)
    }
}
