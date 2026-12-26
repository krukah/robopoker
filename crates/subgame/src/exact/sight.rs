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

    pub fn coarse(self) -> Y {
        self.coarse
    }

    /// Told apart only as finely as `G` does.
    pub fn at<G>(self) -> Sight<G::Key<Fine>, Y>
    where
        G: Grain,
        Fine: Label,
    {
        let Self { fine, coarse } = self;
        Sight::new(G::key(fine), coarse)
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

/// An info set of the same public half, over exact secrets.
pub type ExactInfo<I, Fine> = Composite<PublicOf<I>, Sight<Fine, SecretOf<I>>>;
