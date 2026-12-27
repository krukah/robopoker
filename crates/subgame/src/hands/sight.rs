use crate::*;
use mccfr::*;
use monge::Support;

/// A secret told apart by `fine`, beside the `coarse` one a blueprint knows it by.
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct Sight<Fine, Y> {
    fine: Fine,
    coarse: Y,
}

impl<Fine, Y> Sight<Fine, Y> {
    pub fn new(fine: Fine, coarse: Y) -> Self {
        Self { fine, coarse }
    }

    pub fn fine(self) -> Fine {
        self.fine
    }

    pub fn coarse(self) -> Y {
        self.coarse
    }
}

impl<Fine, Y> Support for Sight<Fine, Y>
where
    Fine: Label,
    Y: CfrSecret,
{
}

impl<Fine, Y> CfrSecret for Sight<Fine, Y>
where
    Fine: Label,
    Y: CfrSecret,
{
}
