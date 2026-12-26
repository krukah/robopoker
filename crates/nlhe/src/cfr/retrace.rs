use crate::*;
use kicker::*;
use mccfr::*;

/// A [`Choice`] at each decision along a recall's own walk. A chance edge is a card-less
/// [`Edge::Draw`], so applying the edges again would deal a **random** board past a street
/// boundary; the walk keeps the one that was dealt.
pub trait Retrace
where
    Self: Encoding<F: CfrInfo<X: CfrPublic<G = NlheGame>>>,
{
    /// The state a decision is read from, `last` being the step into it. The real one, unless the
    /// encoding only holds states an on-tree line reaches.
    fn told(step: Stride, _last: Option<Stride>) -> Game {
        step.game()
    }

    /// Each state of a walk as [`Self::told`], and the edge taken from it.
    fn steps<I>(walk: I) -> impl Iterator<Item = Played<NlheGame>>
    where
        I: Iterator<Item = Stride>,
    {
        walk.scan(None, |last, step| {
            Some(Played(NlheGame::from(Self::told(step, last.replace(step))), NlheEdge::from(step.edge())))
        })
    }

    fn retrace<R>(&self, recall: &R) -> impl Iterator<Item = Choice<InfoOf<Self>>>
    where
        R: Recall,
    {
        self.choices(Self::steps(recall.walk()))
    }
}
