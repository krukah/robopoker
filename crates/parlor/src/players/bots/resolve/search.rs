//! [`Search<B>`] — a subgame solve at every postflop decision, over an inner [`Brain`].
use std::time::Duration;

use deuce::Hole;
use kicker::*;
use nlhe::*;
use subgame::ByBucket;
use subgame::Grain;

use super::Blueprint;
use super::Brain;
use super::Mount;
use super::Solved;
use super::Tag;

pub struct Search<B>
where
    B: Brain,
{
    inner: B,
}

impl<B, H> Mount<H> for Search<B>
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

impl<H> Search<Blueprint<H>>
where
    H: Hindsight,
{
    /// The solve rooted at the current decision, at grain `G`.
    pub fn resolve<G>(&self, recall: &Witness, deadline: Duration) -> Solved
    where
        G: Grain,
    {
        let model = self.model();
        let exact = model.exact::<G>(recall);
        Solved::run(
            model.adapt_full(&exact, recall),
            exact.lift(model.rooted(recall), Hole::from(recall.seen())),
            deadline,
        )
    }
}

impl<H> Brain for Search<Blueprint<H>>
where
    H: Hindsight,
{
    type H = H;

    fn tag(&self) -> Tag {
        self.inner.tag()
    }

    fn model(&self) -> &'static Flagship<H> {
        self.inner.model()
    }

    fn solve(&self, recall: &Witness, _: NlheInfo<H>, deadline: Duration) -> Option<Solved> {
        Some(self.resolve::<ByBucket>(recall, deadline))
    }
}
