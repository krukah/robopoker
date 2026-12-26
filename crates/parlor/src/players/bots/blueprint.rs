//! [`Blueprint`] — the base brain. In-memory blueprint lookup at every
//! decision; no subgame solver. Wrap with [`Sample`](super::Sample) or
//! [`Dirac`](super::Dirac) to get the `blueprint` / `zerotemp`
//! production presets.
use kicker::Hindsight;
use kicker::Myopic;
use nlhe::Flagship;

use super::Brain;
use super::Mount;
use super::Tag;

pub struct Blueprint<H = Myopic>
where
    H: Hindsight,
{
    model: &'static Flagship<H>,
    tag: Tag,
}

impl<H> Mount<H> for Blueprint<H>
where
    H: Hindsight,
{
    fn mount(tag: Tag, model: &'static Flagship<H>) -> Self {
        Self { model, tag }
    }
}

impl<H> Brain for Blueprint<H>
where
    H: Hindsight,
{
    type H = H;

    fn tag(&self) -> Tag {
        self.tag
    }

    fn model(&self) -> &'static Flagship<H> {
        self.model
    }
}
