use super::super::*;
use deuce::*;
use exact::*;
use kicker::*;
use mccfr::*;
use nesting::*;
use rand::Rng;
use rand::SeedableRng;
use rand::rngs::SmallRng;
use rand::seq::IteratorRandom;
use subgame::*;

/// A single-raised pot on the turn, checked to the button.
pub struct Spot;

impl Spot {
    pub const NUTS: &'static str = "ThTd";
    pub const AIR: &'static str = "7s3h";

    /// The decision after `bets`, the button's first, for whoever is to act with `hole`.
    pub fn facing(hole: &str, bets: &[Action]) -> Witness {
        Self::dealt(bets.len() % 2, &[hole, Runout::TURN].concat(), bets)
    }

    /// The button's decision with `hole` on a river it was checked to, after the turn's `bets`.
    fn river(hole: &str, bets: &[Action]) -> Witness {
        Self::dealt(0, &[hole, Runout::TURN, "Ks"].concat(), &[bets, &[Action::Check]].concat())
    }

    /// Every decision of a hand played at random, with raises of any size at all.
    pub fn wander<R>(rng: &mut R) -> Vec<Witness>
    where
        R: Rng,
    {
        let reveals = Card::parse(&[Self::NUTS, Runout::TURN, "Ks"].concat()).expect("cards");
        let seen = |turn, line: &[Action]| {
            Witness::try_arrange(turn, Arrangement::from(reveals.clone()), line.to_vec()).expect("a legal line")
        };
        std::iter::successors(Some(Vec::new()), |line| {
            let head = seen(Turn::Choice(0), line).head();
            head.legal()
                .into_iter()
                .filter(|action| *action != Action::Fold)
                .choose(rng)
                .map(|action| match action {
                    Action::Raise(least) => head.snap(Action::Raise(least + rng.random_range(0..=2 * head.pot()))),
                    action => action,
                })
                .map(|action| [line.as_slice(), &[action]].concat())
        })
        .map_while(|line| match seen(Turn::Choice(0), &line).head().turn() {
            Turn::Choice(seat) => Some(seen(Turn::Choice(seat), &line)),
            _ => None,
        })
        .collect()
    }

    fn dealt(seat: usize, cards: &str, bets: &[Action]) -> Witness {
        let open = Game::root().actionize(Edge::Open(3));
        let call = Game::root().apply(open).actionize(Edge::Call);
        Witness::try_arrange(
            Turn::Choice(seat),
            Arrangement::from(Card::parse(cards).expect("cards")),
            [&[open, call, Action::Check, Action::Check, Action::Check], bets].concat(),
        )
        .expect("a legal line")
    }
}

impl NlheEncoder<Myopic> {
    pub fn covering() -> &'static Self {
        Runout::blueprint().encoder()
    }

    /// The hero's policy after so many trees of the live solve, against a blueprint that knows
    /// nothing.
    fn solved<G>(recall: &Witness, seed: u64, trees: usize) -> Harvested<LiveEdge>
    where
        G: Grain,
    {
        let ref blueprint = Book::default();
        let solver = Self::covering()
            .live::<_, G>(blueprint, &Diary::default(), recall, Seed::from(seed))
            .solve(trees);
        solver
            .harvest(solver.source().sight(Hole::from(recall.seen())))
            .expect("a visit")
    }
}

/// A solve starts where the street did, and plays every bet since: the grid's as an edge, and any
/// other as itself.
#[test]
fn a_solve_starts_where_the_street_did() {
    let edges = |recall: &Witness| {
        let ref root = recall.rewind(recall.opening());
        let entry = NlheGrid::entry(root, recall);
        assert_eq!(entry.line().head().turn(), entry.hero());
        assert!(entry.root().twin().retold().is_none());
        assert_eq!(Game::from(*entry.line().head().twin().real()), recall.head());
        assert_eq!(entry.past().iter().count() + entry.line().edges().len(), recall.actions().len());
        entry.line().edges().to_vec()
    };
    let raise = |numer, denom| NestEdge::Game(NlheEdge::from(Edge::Raise(Odds::new(numer, denom))));
    let off = |game: Game, action, depth| NestEdge::Off(Detour::from(Stride::read(game, action, depth)));
    let check = NestEdge::Game(NlheEdge::from(Edge::Check));
    let open = Spot::facing(Spot::NUTS, &[]);
    let bet = Spot::facing(Spot::NUTS, &[Action::Raise(10)]);
    let (first, second) = (off(open.head(), Action::Raise(10), 0), off(bet.head(), Action::Raise(30), 1));
    assert_eq!(edges(&open), [check]);
    assert_eq!(edges(&Spot::facing(Spot::NUTS, &[Action::Raise(7)])), [check, raise(1, 2)]);
    assert_eq!(edges(&bet), [check, first]);
    assert_eq!(edges(&Spot::facing(Spot::NUTS, &[Action::Raise(10), Action::Raise(30)])), [check, first, second]);
    assert_eq!(edges(&Spot::river(Spot::NUTS, &[Action::Raise(10), Action::Call(10)])), [check]);
}

/// However odd the bets, all-in or a chip short of it, a solve comes to the decision with the very
/// chips that are on the table.
#[test]
fn a_solve_never_drifts_from_the_hand() {
    let ref mut rng = SmallRng::seed_from_u64(0);
    (0..1 << 9)
        .flat_map(|_| Spot::wander(rng))
        .filter(|recall| recall.street() != Street::Pref)
        .for_each(|recall| {
            let entry = NlheGrid::entry(&recall.rewind(recall.opening()), &recall);
            assert_eq!(Game::from(*entry.line().head().twin().real()), recall.head(), "{recall}");
        });
}

/// Past a bet of any size, the solve plays the menus the real stacks leave, and asks the blueprint
/// only about ones that follow a bet of the grid's.
#[test]
fn a_blueprint_is_only_asked_what_it_was_trained_on() {
    let ref before = Spot::facing(Spot::NUTS, &[]);
    let ref blueprint = Book::<NlheInfo>::default();
    let encoder = NlheEncoder::<Myopic>::default();
    let past = NlheGrid::prefix(before);
    let head = NlheGame::from(before.head());
    (before.head().to_raise()..before.head().to_shove())
        .map(Action::Raise)
        .filter_map(|bet| before.try_push(bet).ok())
        .filter_map(|recall| Some((recall.walk().last()?, NlheGrid::entry(before, &recall))))
        .filter(|(step, _)| step.strays())
        .for_each(|(step, ref entry)| {
            let detour = Detour::from(step);
            let public = Nest::new(Trained::new(&encoder, blueprint), entry).public(
                &entry.line().head(),
                std::iter::once(NestEdge::Off(detour)).chain(past.nearest().map(NestEdge::Game)),
            );
            let trained =
                NlhePublic::at(&head.apply(detour.edge()), std::iter::once(detour.edge()).chain(past.nearest()));
            assert_eq!(public.told(), trained);
            assert_eq!(
                public.real().menu().map(Edge::from).collect::<Path>(),
                Game::from(head).apply(detour.action()).choices(1)
            );
        });
}

/// Rollouts follow the picks: the more a better hand leans to folds, the more a bluff is worth.
#[test]
fn a_rollout_plays_on_as_picked() {
    let ref blueprint = Book::default();
    let recall = Spot::facing(Spot::AIR, &[]);
    let ref prefix = NlheGrid::prefix(&recall);
    let (hero, villain) = (NlheTurn::from(0), NlheTurn::from(1));
    let ref at = Horizon::new(prefix, Twin::from(NlheGame::from(recall.head())), hero);
    let value = |lean: Bias, seed: u64| {
        let ref picks = [(hero, Bias::Raise), (villain, lean)]
            .map(|(turn, bias)| (turn, Continuation::from(bias as usize)))
            .into_iter()
            .collect();
        let ref mut rng = SmallRng::seed_from_u64(seed);
        (0..1 << 11)
            .map(|_| NlheEncoder::covering().payoff(blueprint, at, picks, rng))
            .sum::<pokerkit::Utility>()
    };
    assert!(value(Bias::Fold, 0) > value(Bias::Call, 0));
    assert_eq!(value(Bias::Call, 7).to_bits(), value(Bias::Call, 7).to_bits());
}

/// The live solve, off the grid and on it, knows a set from nothing at all.
#[test]
fn a_live_solve_plays_by_strength() {
    let folds = |hole, bet| {
        NlheEncoder::solved::<ByBucket>(&Spot::facing(hole, &[Action::Raise(bet)]), 0, 1 << 11)
            .iter()
            .filter(|reaped| reaped.edge() == NestEdge::Game(NlheEdge::from(Edge::Fold)))
            .map(Reaped::policy)
            .sum::<pokerkit::Probability>()
    };
    [7, 10].into_iter().for_each(|bet| {
        let (nuts, air) = (folds(Spot::NUTS, bet), folds(Spot::AIR, bet));
        assert!(nuts < 0.05, "facing {bet}, a set folds {nuts:.2}");
        assert!(air > 0.5, "facing {bet}, nothing folds {air:.2}");
    });
}

/// One seed settles a solve, rollouts and all.
#[test]
fn a_seed_settles_a_live_solve() {
    let ref recall = Spot::facing(Spot::NUTS, &[Action::Raise(10)]);
    let bits = |seed| {
        NlheEncoder::solved::<ByHand>(recall, seed, 1 << 9)
            .iter()
            .map(|reaped| (reaped.policy().to_bits(), reaped.value().to_bits()))
            .collect::<Vec<_>>()
    };
    assert_eq!(bits(3), bits(3));
    assert_ne!(bits(3), bits(4));
}

/// The blueprint here knows nothing, so what the last solve did with each hand is all that tells one
/// from another once the street is over.
#[test]
fn a_live_solve_starts_from_what_the_last_one_played() {
    let ref blueprint = Book::default();
    let live = |diary: &Diary<Hole>, recall: &Witness| {
        NlheEncoder::covering().live::<_, ByBucket>(blueprint, diary, recall, Seed::from(0))
    };
    let ref turn = Spot::facing(Spot::NUTS, &[]);
    let ref river = Spot::river(Spot::NUTS, &[Action::Raise(7), Action::Call(7)]);
    let first = live(&Diary::default(), turn).solve(1 << 8);
    let half = NestEdge::Game(NlheEdge::from(Edge::Raise(Odds::new(1, 2))));
    let bettors = first
        .source()
        .hands()
        .flat_map(|(hand, secret)| first.strategy(secret).map(move |mix| (hand, mix)))
        .filter(|(_, Scored(edge, _))| *edge == half)
        .map(|(hand, Scored(_, policy))| Scored(hand, policy))
        .collect::<Posterior<_>>();
    let second = live(&std::iter::once((turn.plays().count(), bettors.clone())).collect(), river);
    let held = |turn| {
        second
            .source()
            .ranges()
            .find(|Range(held, _)| *held == NlheTurn::from(turn))
            .map(|Range(_, held)| held.normalize())
            .expect("every player has a range")
    };
    let bettors = second
        .source()
        .hands()
        .map(|(hand, secret)| Scored(secret, bettors.mass(&hand)))
        .collect::<Posterior<_>>()
        .normalize();
    held(0)
        .iter()
        .for_each(|Scored(secret, reach)| assert!((reach - bettors.mass(&secret)).abs() < 1e-5));
    assert!(
        held(0)
            .iter()
            .any(|Scored(secret, reach)| reach > 1.5 * held(1).mass(&secret))
    );
}
