//! [`Nest<B>`] — Modicum-style off-tree action nesting at play time.
//!
//! Wraps an inner [`Brain`] (canonically `Search<Blueprint>`). When the opponent has made
//! an off-tree raise this street, `Nest` re-solves the augmented subgame
//! (`flagship.adapt_nested`) instead of snapping; otherwise it delegates to the inner brain.
use std::collections::BTreeMap;
use std::time::Duration;

use deuce::Hole;
use deuce::Street;
use kicker::*;
use nlhe::*;
use pokerkit::Probability;
use pokerkit::Translated;
use subgame::ByBucket;
use subgame::Grain;
use subgame::SubgameHyperParams;
use subgame::Wrap;

use super::Brain;
use super::Mount;
use super::Solved;
use super::Tag;

pub struct Nest<B>
where
    B: Brain,
{
    inner: B,
}

impl<B, H> Mount<H> for Nest<B>
where
    B: Brain + Mount<H>,
    H: Hindsight,
{
    fn mount(tag: Tag, model: &'static Flagship<H>) -> Self {
        Self {
            inner: B::mount(tag, model),
        }
    }
}

impl<B> Nest<B>
where
    B: Brain,
{
    pub fn inner(&self) -> &B {
        &self.inner
    }

    /// Index one-past the last `Draw` — the start of the current street in a
    /// `typed_history` slice.
    fn street_start(typed: &[Translated<Edge, Action>]) -> usize {
        typed
            .iter()
            .rposition(|s| matches!(s, Translated::Snap(Edge::Draw)))
            .map_or(0, |i| i + 1)
    }

    /// The latest off-tree action in the current street, as `(action_index,
    /// action)`. Off-tree actions are exactly the `Translated::Free` arm — the
    /// whole `Action` flows straight through to `adapt_nested`/`augment`, with
    /// no assumption here about *what* the action is.
    fn current_offtree(typed: &[Translated<Edge, Action>]) -> Option<(usize, Action)> {
        let start = Self::street_start(typed);
        typed[start..].iter().enumerate().rev().find_map(|(k, s)| match s {
            Translated::Free(action) => Some((start + k, *action)),
            Translated::Snap(_) => None,
        })
    }

    /// Roll the recall back by `count` actions (removing the off-tree raise and
    /// everything after it) to reach the nesting entry — the node where the
    /// opponent is about to make the off-tree raise.
    fn rollback(recall: &Witness, count: usize) -> Witness {
        (0..count).fold(recall.clone(), |r, _| r.undo())
    }

    /// The nested solve at grain `G`, if the opponent has bet off-tree this street.
    pub fn resolve<G>(&self, recall: &Witness, deadline: Duration) -> Option<Solved>
    where
        G: Grain,
    {
        let model = self.model();
        let typed = recall.typed_history::<pokerkit::Exact>();
        let game = recall.head();
        Self::current_offtree(&typed)
            .filter(|_| game.street() != Street::Pref && matches!(game.turn(), Turn::Choice(_)))
            .map(|(index, action)| {
                let ref entry = Self::rollback(recall, typed.len() - index);
                let nest = model.nest(entry, action);
                let exact = model.nested::<G>(&nest, entry);
                Solved::run(
                    model.adapt_nested(&exact, entry),
                    exact.lift(model.rooted(recall).augmented(), Hole::from(recall.seen())),
                    deadline,
                )
            })
    }
}

impl<B> Brain for Nest<B>
where
    B: Brain,
{
    type H = B::H;

    fn tag(&self) -> Tag {
        self.inner().tag()
    }

    fn model(&self) -> &'static Flagship<B::H> {
        self.inner().model()
    }

    fn distrib(&self, recall: &Witness) -> BTreeMap<Edge, Probability> {
        self.resolve::<ByBucket>(recall, Duration::from_millis(SubgameHyperParams::get().timeout_ms()))
            .map_or_else(
                || self.inner().distrib(recall),
                |solved| solved.play(&self.policy(recall), self.tag(), recall.head().street()),
            )
    }
}
