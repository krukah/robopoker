use crate::*;
use mccfr::*;

/// What a solve at grain `G` keys each of a [`Sighted`] source's hands by.
pub type KeyOf<N, G> = <G as Grain>::Key<<N as Sighted>::Fine>;
/// The secret such a solve gives each of them.
pub type SightOf<N, G> = Sight<KeyOf<N, G>, SecretOf<N>>;
/// A player's hands, filed under the secrets a source over `N` at grain `G` gives them.
pub type HoldingsOf<N, G> = Holdings<<N as Sighted>::Hand, SightOf<N, G>>;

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

impl<N, R, W, S, const B: usize> Sighted for Tabular<N, R, W, S, B>
where
    N: Sighted,
    R: RegretSchedule,
    W: WeightSchedule,
    S: SamplingScheme,
{
    type Hand = N::Hand;
    type Fine = N::Fine;

    fn hands(&self, game: &GameOf<Self>) -> impl Iterator<Item = Self::Hand> {
        self.encoder().hands(game)
    }

    fn sight(&self, game: &GameOf<Self>, hand: Self::Hand) -> Sight<Self::Fine, SecretOf<Self>> {
        self.encoder().sight(game, hand)
    }

    fn held(&self, game: &GameOf<Self>, turn: TurnOf<Self>) -> Self::Hand {
        self.encoder().held(game, turn)
    }

    fn deal(&self, game: &GameOf<Self>, turn: TurnOf<Self>, hand: Self::Hand) -> Option<GameOf<Self>> {
        self.encoder().deal(game, turn, hand)
    }
}
