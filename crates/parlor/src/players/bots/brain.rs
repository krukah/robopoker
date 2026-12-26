//! [`Brain`] — the trait every bot composition implements.
//!
//! Each cell of the bot-config hypercube is a kind of brain: [`Blueprint`](super::Blueprint) is
//! the base (in-memory lookup); [`Search`](super::Search) wraps an
//! inner brain with a subgame solver, and [`Nest`](super::Nest) wraps that for off-tree bets.
use std::collections::BTreeMap;
use std::time::Duration;

use deuce::Street;
use kicker::*;
use mccfr::Profile;
use mccfr::Scored;
use nlhe::*;
use pokerkit::Probability;
use pokerkit::Utility;
use subgame::SubgameHyperParams;

use super::Solved;
use super::Tag;

pub trait Brain: Send {
    /// What the blueprint's keys keep of earlier streets.
    type H: Hindsight;

    /// The bot's identity + cube coordinate. Used for telemetry labels
    /// and trace fields at every emission site downstream.
    fn tag(&self) -> Tag;
    fn model(&self) -> &'static Flagship<Self::H>;

    /// Override to run a subgame solver. Default = blueprint base (no
    /// solve).
    fn solve(&self, _recall: &Witness, _info: NlheInfo<Self::H>, _deadline: Duration) -> Option<Solved> {
        None
    }

    /// In-memory blueprint policy at the current decision. Both branches
    /// of the postflop pipeline (preflop pass-through and "no-solve"
    /// fallback) read this; solves only measure how far they moved
    /// from it.
    fn policy(&self, recall: &Witness) -> BTreeMap<Edge, Probability> {
        let model = self.model();
        let info = model.key(recall);
        model
            .profile()
            .averaged_strategy(&info)
            .into_iter()
            .filter(|Scored(e, _)| e.is_choice())
            .map(|Scored(e, p)| (recall.reply(Edge::from(e)), p))
            .collect()
    }

    /// The policy to play: the blueprint preflop or without a solve, else the solve's own.
    fn distrib(&self, recall: &Witness) -> BTreeMap<Edge, Probability> {
        let model = self.model();
        let game = recall.head();
        let info = model.rooted(recall);
        if game.street() == Street::Pref {
            return self.policy(recall);
        }
        let tag = self.tag();
        let timeout = Duration::from_millis(SubgameHyperParams::get().timeout_ms());
        let span = tracing::info_span!(
            "subgame.solve",
            variant = tag.label(),
            depth = if tag.config().depth() { "on" } else { "off" },
            world = if tag.config().world() { "on" } else { "off" },
            dirac = if tag.config().dirac() { "on" } else { "off" },
            iterations = tracing::field::Empty,
            regret_norm = tracing::field::Empty,
        );
        let Some(solved) = span.in_scope(|| self.solve(recall, info, timeout)) else {
            return self.policy(recall);
        };
        let visits = solved
            .visits()
            .values()
            .map(|&v| v as Utility)
            .sum::<Utility>()
            .max(1.0);
        let relative = solved.regret() / visits / Utility::from(game.pot().max(1));
        span.record("iterations", solved.iterations());
        span.record("regret_norm", relative);
        solved.emit_postflop(tag, game.street(), game.pot(), relative);
        solved.play(&self.policy(recall), tag, game.street())
    }
}
