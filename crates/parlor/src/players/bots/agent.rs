//! [`Agent`] — the one player behind every [`Bot`].
use super::*;
use crate::Player;
use deuce::Street;
use kicker::*;
use nlhe::Strategy;
use pokerkit::Bot;
use pokerkit::Probability;
use rand::distr::weighted::WeightedIndex;
use rand::prelude::*;
use std::collections::BTreeMap;
use std::time::Duration;
use subgame::Seed;
use subgame::SubgameHyperParams;

/// A [`Bot`] with a blueprint to play from, and [`Notes`] on what it searched this hand.
pub struct Agent {
    bot: Bot,
    model: &'static dyn Model,
    notes: Notes,
}

impl Agent {
    pub fn new(bot: Bot, model: &'static dyn Model) -> Self {
        Self {
            bot,
            model,
            notes: Notes::default(),
        }
    }

    fn bot(&self) -> Bot {
        self.bot
    }

    fn model(&self) -> &'static dyn Model {
        self.model
    }

    fn notes(&self) -> &Notes {
        &self.notes
    }

    fn notes_mut(&mut self) -> &mut Notes {
        &mut self.notes
    }

    /// The policy it plays here, by what it noted of the hand so far.
    pub fn policy(&self, recall: &Witness) -> BTreeMap<Edge, Probability> {
        self.weigh(recall, self.search(recall).as_ref())
    }

    /// The search's policy, or else the blueprint's, by the action each edge comes to. A Dirac bot
    /// takes its peak.
    fn weigh(&self, recall: &Witness, solved: Option<&Solved>) -> BTreeMap<Edge, Probability> {
        let policy = recall.merge(solved.map_or_else(|| self.model().policy(recall), |solved| solved.policy().clone()));
        if self.bot().dirac() { Strategy::argmax_of(&policy) } else { policy }
    }

    /// `None` where it only ever looks up, which is all of preflop, and if time ran out before the
    /// solve learned anything. One hand is always solved from one seed.
    fn search(&self, recall: &Witness) -> Option<Solved> {
        let variant = self.bot().label();
        let deadline = Duration::from_millis(SubgameHyperParams::get().timeout_ms());
        (self.bot().search() && recall.street() != Street::Pref)
            .then(|| {
                self.model()
                    .solve(&self.notes().diary(), recall, Seed::of(recall), deadline)
                    .inspect(|solved| solved.emit(variant, recall, &self.model().policy(recall)))
                    .or_else(|| {
                        tracing::warn!(variant, hand = %recall, "no tree reached the decision; playing the blueprint");
                        None
                    })
            })
            .flatten()
    }

    /// Draws from `policy`, or plays anything legal if it holds no mass.
    fn sample(&self, game: &Game, policy: &BTreeMap<Edge, Probability>) -> Action {
        let ref mut rng = rand::rng();
        let action = WeightedIndex::new(policy.values().copied())
            .ok()
            .and_then(|weights| policy.keys().nth(weights.sample(rng)))
            .map_or_else(
                || *game.legal().choose(rng).expect("a decision has a legal action"),
                |edge| Self::act(game, *edge),
            );
        tracing::debug!(
            player = self.bot().label(),
            policy = %policy.iter().map(|(e, p)| format!("{e}={p:.3}")).collect::<Vec<_>>().join(" "),
            entropy = policy.values().filter(|p| **p > 0.0).map(|p| -p * p.ln()).sum::<Probability>(),
            action = %action,
            "sampled action",
        );
        action
    }

    fn act(game: &Game, edge: Edge) -> Action {
        game.snap(game.actionize(edge))
    }
}

#[async_trait::async_trait]
impl Player for Agent {
    fn shows(&self) -> bool {
        true
    }

    /// Notes the mix the search found, and not a Dirac bot's peak: a hand that nearly took the
    /// action should not be ruled out by it.
    #[tracing::instrument(skip_all, name = "subgame.decide", fields(variant = self.bot().label()))]
    async fn decide(&mut self, recall: &Witness) -> Action {
        self.notes_mut().follow(recall);
        let ref game = recall.head();
        let solved = self.search(recall);
        let action = self.sample(game, &self.weigh(recall, solved.as_ref()));
        if let Some(solved) = solved {
            self.notes_mut()
                .jot(recall.clone(), action, solved.reach(|edge| Self::act(game, edge) == action));
        }
        action
    }
}
