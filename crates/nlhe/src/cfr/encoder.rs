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
/// from PostgreSQL under the `database` feature. `H` is the [`Hindsight`] its keys keep.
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

    fn secret(&self, game: &GameOf<Self>) -> SecretOf<Self> {
        NlheSecret::from(self.abstraction(&game.sweat()))
    }
}

impl<H> NlheEncoder<H>
where
    H: Hindsight,
{
    /// Single Monte Carlo rollout from a frontier game state under biased strategies.
    ///
    /// The rollout's own growing path is a [`Story`], distinct by type from the prefix it
    /// extends, so it can't be fed back in as one by mistake.
    pub(crate) fn biased_rollout<P, R>(&self, profile: &P, at: &Horizon<NlheGame>, picks: Picks, rng: &mut R) -> Utility
    where
        P: Profile<F = NlheInfo<H>>,
        R: rand::Rng + ?Sized,
    {
        let pos = Turn::from(at.internal()).position();
        let mut game = Game::from(*at.game());
        let mut story: Story<NlheGame> = Story::from(at.prefix());
        loop {
            match game.turn() {
                Turn::Terminal => return Self::settle(&game, pos),
                Turn::Chance if game.states().iter().all(|s| *s != State::Betting) => {
                    return (0..Self::RUNOUTS)
                        .map(|_| Self::settle(&Self::runout(game, rng), pos))
                        .sum::<Utility>()
                        / Self::RUNOUTS as Utility;
                }
                Turn::Chance => {
                    story.push(Descent(NlheTurn::chance(), NlheEdge::from(Edge::Draw)));
                    game = game.apply(game.reveal(rng));
                }
                Turn::Choice(i) => {
                    let info = self.encode(&NlheGame::from(game), story.iter().rev().map(|d| d.1));
                    let dist = profile.averaged_strategy(&info);
                    let bias = if i == pos { picks.own() } else { picks.other() };
                    let edge = Self::sample_biased(&dist, bias, rng);
                    let action = game.actionize(Edge::from(edge));
                    story.push(Descent(NlheTurn::from(i), edge));
                    game = game.apply(game.snap(action));
                }
            }
        }
    }

    /// Boards an all-in is averaged over. They cost far less than the line that reached it, and
    /// whole stacks riding on one of them is most of a rollout's noise.
    const RUNOUTS: usize = 1 << 4;

    fn runout<R>(mut game: Game, rng: &mut R) -> Game
    where
        R: rand::Rng + ?Sized,
    {
        while game.turn() == Turn::Chance {
            game = game.apply(game.reveal(rng));
        }
        game
    }

    fn settle(game: &Game, position: usize) -> Utility {
        game.settlements()
            .get(position)
            .map(|s| Utility::from(s.won()))
            .expect("valid position")
    }

    /// Samples an edge of a blueprint policy, tilted toward one kind of action.
    fn sample_biased<R>(dist: &Over<NlheEdge, Policy>, bias: Continuation, rng: &mut R) -> NlheEdge
    where
        R: rand::Rng + ?Sized,
    {
        dist.iter()
            .map(|Scored(edge, policy)| Scored(*edge, policy * Self::tilt(Edge::from(*edge), bias)))
            .draw(rng)
            .expect("some edge to follow")
    }

    /// How much likelier each continuation makes `edge`: 0 is the blueprint itself, and the rest
    /// favor folding, calling and raising in turn.
    fn tilt(edge: Edge, bias: Continuation) -> Probability {
        match bias.index() {
            1 if edge.is_folded() => FrontierHyperParams::get().bias(),
            2 if !edge.is_folded() && !edge.is_aggro() => FrontierHyperParams::get().bias(),
            3 if edge.is_aggro() => FrontierHyperParams::get().bias(),
            _ => 1.0,
        }
    }
}

/// Frontier payoffs from biased rollouts: the mean over playouts where the two players
/// follow their continuations of the blueprint.
impl<H> Frontier<{ pokerkit::FRONTIER_LEAVES }> for NlheEncoder<H>
where
    H: Hindsight,
{
    fn holding(&self, game: &GameOf<Self>, turn: TurnOf<Self>) -> SecretOf<Self> {
        NlheSecret::from(self.abstraction(&game.sweat_at(Turn::from(turn).position())))
    }

    fn payoff<P, R>(&self, blueprint: &P, at: &Horizon<NlheGame>, picks: Picks, rng: &mut R) -> Utility
    where
        P: Profile<F = NlheInfo<H>>,
        R: rand::Rng + ?Sized,
    {
        let rollouts = FrontierHyperParams::get().rollouts();
        (0..rollouts)
            .map(|_| self.biased_rollout(blueprint, at, picks, rng))
            .sum::<Utility>()
            / rollouts as Utility
    }
}

impl<H> Redeal for NlheEncoder<H>
where
    H: Hindsight,
{
    /// Rejection-samples a hole in the secret's bucket. `MAX_REJECTIONS` misses give up on it:
    /// one inconsistent hand beats crashing a 10-hour benchmark.
    fn redeal<R>(&self, game: &GameOf<Self>, deal: DealOf<Self>, rng: &mut R) -> Option<GameOf<Self>>
    where
        R: rand::Rng + ?Sized,
    {
        const MAX_REJECTIONS: usize = 10_000;
        let position = Turn::from(deal.turn()).position();
        let baseline = Game::from(*game);
        let available = Hand::or(Hand::from(baseline.deck()), Hand::from(baseline.seats()[position].cards()));
        let mut holes = std::iter::repeat_with(|| Deck::from(available).hole(rng))
            .map(|hole| NlheGame::from(baseline.deal(position, hole)));
        let Some(secret) = deal.secret() else {
            return holes.next();
        };
        let dealt = holes
            .take(MAX_REJECTIONS)
            .find(|game| NlheSecret::from(self.abstraction(&game.sweat_at(position))) == secret);
        if dealt.is_none() {
            tracing::warn!(
                ?secret,
                max_rejections = MAX_REJECTIONS,
                "rejection sampling exhausted; falling back to unconstrained hole",
            );
        }
        dealt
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
