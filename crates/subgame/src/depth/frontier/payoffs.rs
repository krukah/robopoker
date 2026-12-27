use crate::Continuation;
use mccfr::units::Utility;

/// What each of the walker's replies to the others' picks wins it.
#[derive(Debug, Clone, Copy)]
pub struct Payoffs<const D: usize>([Utility; D]);

impl<const D: usize> Payoffs<D> {
    pub fn tabulate(mut f: impl FnMut(Continuation) -> Utility) -> Self {
        Self(std::array::from_fn(|reply| f(Continuation::from(reply))))
    }

    pub fn get(&self, reply: Continuation) -> Utility {
        self.0[reply.index()]
    }
}
