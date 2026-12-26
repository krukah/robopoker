//! Uniform construction shape for every layer of the bot-config stack.
//!
//! Every layer (base [`Blueprint`](super::Blueprint), [`Brain`](super::Brain) wrappers
//! [`Search`](super::Search) / [`Nest`](super::Nest) / [`Dirac`](super::Dirac), and the
//! [`Agent`](super::Agent) on top) takes the same `(Tag, &'static Flagship<H>)` pair.
use kicker::Hindsight;
use nlhe::Flagship;

use super::Tag;

pub trait Mount<H>: Sized
where
    H: Hindsight,
{
    fn mount(tag: Tag, model: &'static Flagship<H>) -> Self;
}
