use mccfr::units::*;
use mccfr::*;
use subgame::*;

/// One decision, taken to win the most off players who keep to the blueprint.
///
/// The hero knows what the others would have done with each hand, so it holds a range for every one
/// of them. It prices each edge as if it would then go on in the best of `D` ways, though at its
/// next turn it decides again.
pub struct LocalResponse<N, const D: usize>
where
    N: Source + Sighted,
{
    source: N,
    entry: Entry<GameOf<N>>,
    deals: Vec<Scored<GameOf<N>>>,
}

impl<N, const D: usize> LocalResponse<N, D>
where
    N: Source + Sighted,
{
    /// The decision `entry` starts at. `ranges` holds what every player has as the others see it, and
    /// the hero's own goes unread. Each way to deal the others is priced, so more than one of them
    /// takes a while.
    pub fn new<R>(source: N, entry: Entry<GameOf<N>>, ranges: R) -> Self
    where
        R: IntoIterator<Item = Range<TurnOf<N>, N::Hand>>,
    {
        const { assert!(0 < D && D <= N::PICKS, "the hero can go on only in ways its source can price") };
        assert!(entry.root().turn() == entry.hero(), "the hero is the one to act");
        Self {
            deals: ranges
                .into_iter()
                .filter(|Range(turn, _)| *turn != entry.hero())
                .fold(vec![Scored(entry.root(), 1.0)], |ref deals, ref range| Self::dealt(&source, deals, range)),
            entry,
            source,
        }
    }

    /// The best of `edges`, which need not be ones the blueprint knows.
    pub fn respond<I, R>(&self, edges: I, rng: &mut R) -> EdgeOf<N>
    where
        I: IntoIterator<Item = EdgeOf<N>>,
        R: rand::Rng + ?Sized,
    {
        edges
            .into_iter()
            .map(|edge| Scored(edge, self.value(edge, rng)))
            .max_by(|Scored(_, a), Scored(_, b)| a.total_cmp(b))
            .map(|Scored(edge, _)| edge)
            .expect("a decision has an edge")
    }

    /// What `edge` wins the hero, on average over the others' hands.
    pub fn value<R>(&self, edge: EdgeOf<N>, rng: &mut R) -> Utility
    where
        R: rand::Rng + ?Sized,
    {
        let hero = self.entry().hero();
        let ref walk = self
            .entry()
            .past()
            .into_iter()
            .chain(std::iter::once(Descent(hero, edge)))
            .collect::<Prefix<_>>();
        Continuation::all::<D>()
            .map(|pick| {
                let ref picks = Self::picks(hero, pick);
                self.deals()
                    .iter()
                    .map(|Scored(game, reach)| {
                        let ref at = Horizon::new(walk, Twin::from(game.apply(edge)), hero);
                        reach * self.source().payoff(at, picks, rng)
                    })
                    .sum::<Utility>()
            })
            .fold(Utility::NEG_INFINITY, Utility::max)
            / self.deals().iter().map(|Scored(_, reach)| reach).sum::<Probability>()
    }

    /// `deals`, with one more player holding each hand it could.
    fn dealt(
        source: &N,
        deals: &[Scored<GameOf<N>>],
        Range(turn, held): &Range<TurnOf<N>, N::Hand>,
    ) -> Vec<Scored<GameOf<N>>> {
        deals
            .iter()
            .flat_map(|Scored(game, reach)| {
                held.iter()
                    .filter_map(move |Scored(hand, mass)| Some(Scored(source.deal(game, *turn, hand)?, reach * mass)))
            })
            .collect()
    }

    /// The hero goes on with `pick`, and everyone else as the blueprint does.
    fn picks(hero: TurnOf<N>, pick: Continuation) -> Picks<TurnOf<N>> {
        (0..<TurnOf<N>>::players())
            .map(<TurnOf<N>>::from)
            .map(|turn| (turn, if turn == hero { pick } else { Continuation::default() }))
            .collect()
    }

    fn source(&self) -> &N {
        &self.source
    }

    fn entry(&self) -> &Entry<GameOf<N>> {
        &self.entry
    }

    fn deals(&self) -> &[Scored<GameOf<N>>] {
        &self.deals
    }
}
