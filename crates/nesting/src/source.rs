use crate::*;
use mccfr::units::Utility;
use mccfr::*;
use subgame::*;

/// A source over games that may leave the blueprint's tree. The solve plays the real action; the
/// blueprint is asked about the hand it was trained on, with a stand-in for the off-tree action.
///
/// `played` is all that was really done, the hand's start first. An off-tree action of it is on the
/// menu where it was taken, and nowhere else.
pub struct Nest<N>
where
    N: Encoding,
    GameOf<N>: Augmentable,
{
    inner: N,
    played: Vec<EdgeOf<Self>>,
}

impl<N> Nest<N>
where
    N: Encoding,
    GameOf<N>: Augmentable,
{
    /// Offers every off-tree action on the way in.
    pub fn new(inner: N, entry: &Entry<GameOf<Self>>) -> Self {
        Self {
            inner,
            played: entry
                .past()
                .iter()
                .map(|Descent(_, edge)| *edge)
                .chain(entry.line().edges().iter().copied())
                .collect(),
        }
    }

    fn inner(&self) -> &N {
        &self.inner
    }

    fn played(&self) -> &[EdgeOf<Self>] {
        &self.played
    }

    /// The off-tree action taken after `past`, which comes latest first.
    fn offer(&self, past: &[EdgeOf<Self>]) -> Option<OffOf<N>> {
        self.played()
            .get(past.len())
            .copied()
            .and_then(NestEdge::off)
            .filter(|_| past.iter().rev().eq(&self.played()[..past.len()]))
    }
}

impl<N> CfrSpec for Nest<N>
where
    N: Encoding,
    GameOf<N>: Augmentable,
{
    type F = NestInfo<InfoOf<N>, OffOf<N>>;
}

impl<N> Encoding for Nest<N>
where
    N: Encoding,
    GameOf<N>: Augmentable,
{
    fn public<P>(&self, game: &GameOf<Self>, past: P) -> PublicOf<Self>
    where
        P: IntoIterator<Item = EdgeOf<Self>>,
    {
        let past = past.into_iter().collect::<smallvec::SmallVec<[_; 16]>>();
        let public = |game: &GameOf<N>| {
            self.inner()
                .public(game, past.iter().map(|edge| edge.canonical::<GameOf<N>>()))
        };
        NestPublic::new(
            self.offer(&past),
            past.iter().copied().filter_map(NestEdge::off).count(),
            public(game.twin().real()),
            game.twin().retold().map(public),
        )
    }

    fn secret(&self, game: &GameOf<Self>, turn: TurnOf<Self>) -> SecretOf<Self> {
        self.inner().secret(game.twin().real(), turn)
    }
}

impl<N> Source for Nest<N>
where
    N: Source,
    GameOf<N>: Augmentable,
{
    type Blueprint = View<N::Blueprint, NestLens<InfoOf<N>>>;

    const PICKS: usize = N::PICKS;
    const REACH: usize = N::REACH;

    fn blueprint(&self) -> Self::Blueprint {
        View::new(self.inner().blueprint())
    }

    fn payoff<R>(&self, at: &Horizon<GameOf<Self>>, picks: &Picks<TurnOf<Self>>, rng: &mut R) -> Utility
    where
        R: rand::Rng + ?Sized,
    {
        let ref walk = at
            .prefix()
            .iter()
            .map(|Descent(turn, edge)| Descent(*turn, edge.canonical::<GameOf<N>>()))
            .collect::<Prefix<_>>();
        self.inner()
            .payoff(&Horizon::new(walk, *at.twin().real().twin(), at.walker()), picks, rng)
    }
}

impl<N> Sighted for Nest<N>
where
    N: Sighted,
    GameOf<N>: Augmentable,
{
    type Hand = N::Hand;
    type Fine = N::Fine;

    fn hands(&self, game: &GameOf<Self>) -> impl Iterator<Item = Self::Hand> {
        self.inner().hands(game.twin().real())
    }

    fn sight(&self, game: &GameOf<Self>, hand: Self::Hand) -> Sight<Self::Fine, SecretOf<Self>> {
        self.inner().sight(game.twin().real(), hand)
    }

    fn held(&self, game: &GameOf<Self>, turn: TurnOf<Self>) -> Self::Hand {
        self.inner().held(game.twin().real(), turn)
    }

    fn deal(&self, game: &GameOf<Self>, turn: TurnOf<Self>, hand: Self::Hand) -> Option<GameOf<Self>> {
        game.try_map(|game| self.inner().deal(game, turn, hand))
    }
}
