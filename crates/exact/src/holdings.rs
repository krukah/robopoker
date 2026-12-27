use crate::*;
use mccfr::*;
use subgame::*;

/// A player's hands, filed under the secrets a source over `N` at grain `G` gives them.
pub type HoldingsOf<N, G> = Holdings<<N as Sighted>::Hand, SightOf<N, G>>;

/// One player's hands with the reach of each, by the secret a solve gives them.
pub struct Holdings<H, Y>(FxHashMap<Y, Vec<Scored<H>>>);

impl<H, Y> Holdings<H, Y>
where
    H: Copy,
    Y: CfrSecret,
{
    /// The range over secrets, each with the reach of all its hands.
    pub fn posterior(&self) -> Posterior<Y> {
        self.0
            .iter()
            .map(|(secret, hands)| Scored(*secret, hands.iter().map(|Scored(_, reach)| reach).sum()))
            .collect()
    }

    /// One of `secret`'s hands by reach, or `None` if none of them has any.
    pub fn draw<R>(&self, secret: &Y, rng: &mut R) -> Option<H>
    where
        R: rand::Rng + ?Sized,
    {
        self.0[secret].iter().copied().draw(rng)
    }
}

impl<H, Y> Holdings<H, Y>
where
    Y: Label,
{
    /// Puts `hand` under `secret`, returning self for chaining.
    #[must_use]
    pub fn file(mut self, secret: Y, hand: Scored<H>) -> Self {
        self.0.entry(secret).or_default().push(hand);
        self
    }
}

impl<H, Y> Default for Holdings<H, Y> {
    fn default() -> Self {
        Self(FxHashMap::default())
    }
}
