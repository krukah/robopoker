use crate::*;
use mccfr::*;

/// A source whose hands can be told apart more finely than its abstraction does.
pub trait Sighted: Encoding {
    /// Concrete private cards.
    type Hand: Label;
    /// Hands that differ only by a symmetry of the game, which lose nothing by sharing a key.
    type Fine: Label;

    /// Every hand the public cards leave possible.
    fn hands(&self, game: &GameOf<Self>) -> impl Iterator<Item = Self::Hand>;
    /// `hand`'s own label, beside its bucket.
    fn sight(&self, game: &GameOf<Self>, hand: Self::Hand) -> Sight<Self::Fine, SecretOf<Self>>;
    /// The hand `turn` holds.
    fn held(&self, game: &GameOf<Self>, turn: TurnOf<Self>) -> Self::Hand;
    /// `game` with `turn` holding `hand`, unless another player has one of its cards.
    fn deal(&self, game: &GameOf<Self>, turn: TurnOf<Self>, hand: Self::Hand) -> Option<GameOf<Self>>;
}
