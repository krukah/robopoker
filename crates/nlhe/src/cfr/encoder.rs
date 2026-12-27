use super::*;
use deuce::*;
use kicker::*;
use mccfr::*;
use pokerkit::*;
use std::collections::BTreeMap;
use subgame::*;

/// Maps poker game states to info-set identifiers, via a lookup table from
/// suit-isomorphic hands ([`Isomorphism`]) to strategic abstraction buckets
/// ([`Abstraction`]) — the output of the k-means clustering pipeline, hydrated
/// from PostgreSQL under the `server` feature. `H` is the [`Hindsight`] its keys keep.
#[derive(Default)]
pub struct NlheEncoder<H = Myopic>(
    pub(super) BTreeMap<Isomorphism, Abstraction>,
    pub(super) std::marker::PhantomData<H>,
);

impl<H> NlheEncoder<H> {
    /// Abstraction bucket for an observation, via its canonical isomorphism.
    /// Panics if the isomorphism is not in the lookup table.
    pub fn abstraction(&self, obs: &Observation) -> Abstraction {
        self.0
            .get(&Isomorphism::from(*obs))
            .copied()
            .expect("isomorphism not found in abstraction lookup")
    }
}

/// A blueprint holds only the menus on-tree bets leave, so an off-grid one is retold as its edge.
impl<H> Retrace for NlheEncoder<H>
where
    H: Hindsight,
{
    fn told(step: Stride, last: Option<Stride>) -> Game {
        last.map_or(step.game(), |last| step.game().retold(&last.game(), last.edge()))
    }
}

impl<H> Suppose for NlheEncoder<H>
where
    H: Hindsight,
{
    type Hand = Hole;
    type Line = Witness;

    fn candidates(&self, line: &Witness, turn: NlheTurn) -> impl Iterator<Item = Hole> {
        let seen = line.seen();
        let gone = if turn == NlheTurn::narrator(line) { *seen.public() } else { Hand::from(seen) };
        HandIterator::from((2, gone)).map(Hole::from)
    }

    fn bucket(&self, line: &Witness, hand: Hole) -> NlheSecret {
        NlheSecret::from(self.abstraction(&Observation::from((Hand::from(hand), *line.seen().public()))))
    }

    /// The other seat gets an inert stub: any two cards still in the deck. Bets read as they do in
    /// `line`, since how one reads may depend on the cards the state holds.
    fn suppose(&self, line: &Witness, turn: NlheTurn, hand: Hole) -> impl Iterator<Item = Played<NlheGame>> {
        let hole = Hand::from(hand);
        let stub = HandIterator::from((2, Hand::add(hole, *line.seen().public())))
            .next()
            .expect("stub hole");
        let (pov, foe) = if turn == NlheTurn::narrator(line) { (hole, stub) } else { (stub, hole) };
        let reveals = pov
            .chain(line.arr().iter().skip(Street::Pref.n_observed()))
            .collect::<Arrangement>();
        Self::steps(
            line.walk()
                .zip(Perfect::from((line.replace(reveals), Hole::from(foe))).states())
                .map(|(step, game)| step.retell(game)),
        )
        .collect::<smallvec::SmallVec<[_; 16]>>()
        .into_iter()
    }
}

impl<H> mccfr::CfrSpec for NlheEncoder<H>
where
    H: Hindsight,
{
    type F = NlheInfo<H>;
}

impl<H> mccfr::Encoding for NlheEncoder<H>
where
    H: Hindsight,
{
    fn public<P>(&self, game: &GameOf<Self>, past: P) -> PublicOf<Self>
    where
        P: IntoIterator<Item = EdgeOf<Self>>,
    {
        NlhePublic::at(game, past)
    }

    fn secret(&self, game: &GameOf<Self>, turn: NlheTurn) -> SecretOf<Self> {
        NlheSecret::from(self.abstraction(&match Turn::from(turn) {
            Turn::Choice(position) => game.sweat_at(position),
            _ => game.sweat(),
        }))
    }
}

/// Payoffs by rollout: the mean over playouts of the blueprint, each player's tilted as it picked.
impl<H> Frontier for NlheEncoder<H>
where
    H: Hindsight,
{
    const PICKS: usize = Bias::COUNT;

    fn payoff<P, R>(&self, blueprint: &P, at: &Horizon<NlheGame>, picks: &Picks<NlheTurn>, rng: &mut R) -> Utility
    where
        P: Profile<F = NlheInfo<H>>,
        R: rand::Rng + ?Sized,
    {
        let rollouts = FrontierHyperParams::get().rollouts();
        (0..rollouts)
            .map(|_| self.rollout(blueprint, at, picks, rng))
            .sum::<Utility>()
            / rollouts as Utility
    }
}

impl<H> NlheEncoder<H>
where
    H: Hindsight,
{
    /// Boards an all-in is averaged over. They cost far less than the line that reached it, and
    /// whole stacks riding on one of them is most of a rollout's noise.
    const RUNOUTS: usize = 1 << 4;

    /// One playout to the end of the hand. Its own path is a [`Story`], distinct by type from the
    /// prefix it extends, so it can't be fed back in as one by mistake.
    fn rollout<P, R>(&self, blueprint: &P, at: &Horizon<NlheGame>, picks: &Picks<NlheTurn>, rng: &mut R) -> Utility
    where
        P: Profile<F = NlheInfo<H>>,
        R: rand::Rng + ?Sized,
    {
        let mut twin = at.twin();
        let mut story = Story::from(at.prefix());
        loop {
            let game = Game::from(*twin.real());
            let turn = twin.real().turn();
            match game.turn() {
                Turn::Terminal => return twin.real().payoff(at.walker()),
                Turn::Chance if game.states().iter().all(|s| *s != State::Betting) => {
                    return (0..Self::RUNOUTS)
                        .map(|_| NlheGame::from(Self::runout(game, rng)).payoff(at.walker()))
                        .sum::<Utility>()
                        / Self::RUNOUTS as Utility;
                }
                Turn::Chance => {
                    let draw = game.reveal(rng);
                    story.push(Descent(turn, NlheEdge::from(Edge::Draw)));
                    twin = twin.map(|game| NlheGame::from(Game::from(*game).apply(draw)));
                }
                Turn::Choice(_) => {
                    let info = self.encode(twin.told(), story.iter().rev().map(|d| d.1));
                    let edge = Self::lean(&blueprint.averaged_strategy(&info), Bias::from(picks.of(turn)), rng);
                    let real = NlheEdge::from(game.reply(twin.told().as_ref(), Edge::from(edge)));
                    story.push(Descent(turn, edge));
                    twin = Twin::new(twin.real().apply(real), twin.retold().map(|told| told.apply(edge)));
                }
            }
        }
    }

    fn runout<R>(mut game: Game, rng: &mut R) -> Game
    where
        R: rand::Rng + ?Sized,
    {
        while game.turn() == Turn::Chance {
            game = game.apply(game.reveal(rng));
        }
        game
    }

    /// Samples an edge of a blueprint policy, tilted by `bias`.
    fn lean<R>(policy: &Over<NlheEdge, Policy>, bias: Bias, rng: &mut R) -> NlheEdge
    where
        R: rand::Rng + ?Sized,
    {
        policy
            .iter()
            .map(|Scored(edge, policy)| Scored(*edge, policy * bias.tilt(Edge::from(*edge))))
            .draw(rng)
            .expect("some edge to follow")
    }
}

impl<H> Sighted for NlheEncoder<H>
where
    H: Hindsight,
{
    type Hand = Hole;
    type Fine = Isomorphism;

    fn hands(&self, game: &GameOf<Self>) -> impl Iterator<Item = Hole> {
        HandIterator::from((2, Hand::from(Game::from(*game).board()))).map(Hole::from)
    }

    fn sight(&self, game: &GameOf<Self>, hand: Hole) -> Sight<Isomorphism, NlheSecret> {
        let observation = Observation::from((Hand::from(hand), Hand::from(Game::from(*game).board())));
        Sight::new(Isomorphism::from(observation), NlheSecret::from(self.abstraction(&observation)))
    }

    fn held(&self, game: &GameOf<Self>, turn: NlheTurn) -> Hole {
        Game::from(*game).seats()[Turn::from(turn).position()].cards()
    }

    fn deal(&self, game: &GameOf<Self>, turn: NlheTurn, hand: Hole) -> Option<GameOf<Self>> {
        let position = Turn::from(turn).position();
        let game = Game::from(*game);
        game.seats()
            .iter()
            .enumerate()
            .filter(|(seat, _)| *seat != position)
            .all(|(_, seat)| !Hand::overlaps(&Hand::from(seat.cards()), &Hand::from(hand)))
            .then(|| NlheGame::from(game.deal(position, hand)))
    }
}

#[cfg(feature = "server")]
#[async_trait::async_trait]
impl<H> daybook::Hydrate for NlheEncoder<H>
where
    H: Hindsight,
{
    /// Streams rows from the database one at a time, avoiding the peak
    /// memory spike of buffering all 138M rows as `Vec<Row>`.
    async fn hydrate(client: std::sync::Arc<tokio_postgres::Client>) -> Self {
        use futures::StreamExt;
        tracing::debug!("{:<32}{:<32}", "loading isomorphism", "from database");
        let sql = format!("SELECT obs, abs FROM {}", daybook::isomorphism());
        let params: Vec<&(dyn tokio_postgres::types::ToSql + Sync)> = vec![];
        let stream = client.query_raw(&sql, params).await.expect("isomorphism query");
        futures::pin_mut!(stream);
        let mut lookup = BTreeMap::new();
        let mut count = 0usize;
        while let Some(row) = stream.next().await {
            let row = row.expect("isomorphism row");
            let obs = row.get::<_, Isomorphism>(0);
            let abs = row.get::<_, Abstraction>(1);
            lookup.insert(obs, abs);
            count += 1;
            if count.is_multiple_of(10_000_000) {
                tracing::debug!("{:<32}{:<32}", format!("{count:>16} isomorphisms"), "from database");
            }
        }
        tracing::debug!("{:<32}{:<32}", format!("{count:>16} isomorphisms"), "from database");
        Self(lookup, std::marker::PhantomData)
    }
}
