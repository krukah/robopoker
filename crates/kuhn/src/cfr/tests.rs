// Equilibrium values and their μ + 4σ tolerances are derived in README.md.

use crate::*;
use mccfr::*;
use std::io::Write;
use subgame::*;

const N18: usize = 1 << 18;

macro_rules! kuhn {
    ($S:ident, $R:ident, $W:ident, $tol:expr) => {
        paste::paste! {
            #[test]
            fn [<$S:lower _ $R:lower _ $W:lower>]() {
                let solver = Tabular::<KuhnEncoder, $R, $W, $S, 1>::default().solve(N18);
                let e = Grower::exploitability(&solver);
                println!("{} + {} + {}: exploitability = {:.4}", stringify!($S), stringify!($R), stringify!($W), e);
                assert!(e < $tol, "exploitability {:.4} >= {:.3}", e, $tol);
            }
        }
    };
}

impl Info {
    fn view(rank: Rank, node: History) -> KuhnInfo {
        Self::kuhn_info(true, rank, node)
    }
}

/// Regression guard: `sampling_strategy` must be a true probability distribution (Σ ≈
/// 1), so reaches divide by the same probability `Draw` draws with.
#[test]
fn sampling_strategy_is_normalized() {
    let solver = Tabular::<KuhnEncoder, FlooredRegret, LinearWeight, ExternalSampling, 1>::default().solve(1 << 12);
    let p = solver.profile();
    for rank in [Rank::J, Rank::Q, Rank::K] {
        for node in [History::Open, History::Bet, History::Check, History::CheckBet] {
            let info = Info::view(rank, node);
            let sum = p.sampling_strategy(&info).iter().map(|Scored(_, q)| q).sum::<f32>();
            assert!((sum - 1.0).abs() < 1e-4, "sampling_strategy({rank:?}, {node:?}) sums to {sum:.5}, not 1");
        }
    }
}

#[test]
#[rustfmt::skip]
fn nash_equilibrium() {
    let solver = Tabular::<KuhnEncoder, FlooredRegret, LinearWeight, ExternalSampling, 1>::default().solve(N18);
    let p = solver.profile();
    let policy = |r, h, e: KuhnEdge| p.averaged_policy(&Info::view(r, h), &e);
    let near = |v: f32, target: f32, tol: f32, label: &str| {
        assert!((v - target).abs() < tol, "{label}: {v:.3} not within ±{tol} of {target:.3}");
    };
    let misses = KuhnNash::misses(|info, edge| p.averaged_policy(info, edge), 1.);
    assert!(misses.is_empty(), "{misses:#?}");
    // structural invariant: K opens 3x J's bluff rate
    let k_bet = policy(Rank::K, History::Open, KuhnEdge::Bet);
    let j_bet = policy(Rank::J, History::Open, KuhnEdge::Bet);
    near(k_bet / j_bet, 3.0, 0.4, "k/a ≈ 3");
}

#[test]
#[rustfmt::skip]
fn converged_solution() {
    let solver = Tabular::<KuhnEncoder, FlooredRegret, LinearWeight, ExternalSampling, 1>::default().solve(N18);
    let profile = solver.profile();
    let mut out = std::io::stdout().lock();
    writeln!(out, "\n=== Opening Ranges ===").expect("stdout");
    for (info, edges) in solver.profile().encounters() {
        let s = format!("{info}");
        if s == "J|" || s == "Q|" || s == "K|" {
            for edge in edges.edges() {
                writeln!(out, "  {} {:>5}  avg={:.3}", s, edge, profile.averaged_policy(info, edge)).expect("stdout");
            }
        }
    }
    writeln!(out, "\n=== Full Solution ===").expect("stdout");
    for (info, edges) in solver.profile().encounters() {
        for edge in edges.edges() {
            writeln!(out,
                "{:>12} {:>5}  avg={:.3}  inst={:.3}",
                format!("{info}"), format!("{edge}"),
                profile.averaged_policy(info, edge), profile.instant_policy(info, edge),
            ).expect("stdout");
        }
    }
}

//                                                                  tolerance
#[rustfmt::skip] kuhn!(ExternalSampling, SummedRegret,     ConstantWeight,     0.020);
#[rustfmt::skip] kuhn!(ExternalSampling, SummedRegret,     LinearWeight,       0.025);
#[rustfmt::skip] kuhn!(ExternalSampling, SummedRegret,     QuadraticWeight,    0.025);
#[rustfmt::skip] kuhn!(ExternalSampling, SummedRegret,     ExponentialWeight,  0.030);
#[rustfmt::skip] kuhn!(ExternalSampling, LinearRegret,     ConstantWeight,     0.020);
#[rustfmt::skip] kuhn!(ExternalSampling, LinearRegret,     LinearWeight,       0.020);
#[rustfmt::skip] kuhn!(ExternalSampling, LinearRegret,     QuadraticWeight,    0.030);
#[rustfmt::skip] kuhn!(ExternalSampling, LinearRegret,     ExponentialWeight,  0.025);
#[rustfmt::skip] kuhn!(ExternalSampling, FlooredRegret,    ConstantWeight,     0.020);
#[rustfmt::skip] kuhn!(ExternalSampling, FlooredRegret,    LinearWeight,       0.020);
#[rustfmt::skip] kuhn!(ExternalSampling, FlooredRegret,    QuadraticWeight,    0.020);
#[rustfmt::skip] kuhn!(ExternalSampling, FlooredRegret,    ExponentialWeight,  0.020);
#[rustfmt::skip] kuhn!(ExternalSampling, AsymmetricRegret, ConstantWeight,     0.020);
#[rustfmt::skip] kuhn!(ExternalSampling, AsymmetricRegret, LinearWeight,       0.020);
#[rustfmt::skip] kuhn!(ExternalSampling, AsymmetricRegret, QuadraticWeight,    0.035);
#[rustfmt::skip] kuhn!(ExternalSampling, AsymmetricRegret, ExponentialWeight,  0.030);
#[rustfmt::skip] kuhn!(ExternalSampling, DiscountedRegret, ConstantWeight,     0.020);
#[rustfmt::skip] kuhn!(ExternalSampling, DiscountedRegret, LinearWeight,       0.020);
#[rustfmt::skip] kuhn!(ExternalSampling, DiscountedRegret, QuadraticWeight,    0.020);
#[rustfmt::skip] kuhn!(ExternalSampling, DiscountedRegret, ExponentialWeight,  0.020);
#[rustfmt::skip] kuhn!(PrunableSampling, FlooredRegret,    ConstantWeight,     0.020);
#[rustfmt::skip] kuhn!(PrunableSampling, FlooredRegret,    LinearWeight,       0.020);
#[rustfmt::skip] kuhn!(PrunableSampling, FlooredRegret,    QuadraticWeight,    0.020);
#[rustfmt::skip] kuhn!(PrunableSampling, FlooredRegret,    ExponentialWeight,  0.020);
#[rustfmt::skip] kuhn!(PrunableSampling, AsymmetricRegret, ConstantWeight,     0.020);
#[rustfmt::skip] kuhn!(PrunableSampling, AsymmetricRegret, LinearWeight,       0.020);
#[rustfmt::skip] kuhn!(PrunableSampling, AsymmetricRegret, QuadraticWeight,    0.030);
#[rustfmt::skip] kuhn!(PrunableSampling, AsymmetricRegret, ExponentialWeight,  0.025);
#[rustfmt::skip] kuhn!(PrunableSampling, DiscountedRegret, ConstantWeight,     0.020);
#[rustfmt::skip] kuhn!(PrunableSampling, DiscountedRegret, LinearWeight,       0.020);
#[rustfmt::skip] kuhn!(PrunableSampling, DiscountedRegret, QuadraticWeight,    0.020);
#[rustfmt::skip] kuhn!(PrunableSampling, DiscountedRegret, ExponentialWeight,  0.020);
#[rustfmt::skip] kuhn!(PluribusSampling, FlooredRegret,    ConstantWeight,     0.020);
#[rustfmt::skip] kuhn!(PluribusSampling, FlooredRegret,    LinearWeight,       0.020);
#[rustfmt::skip] kuhn!(PluribusSampling, FlooredRegret,    QuadraticWeight,    0.020);
#[rustfmt::skip] kuhn!(PluribusSampling, FlooredRegret,    ExponentialWeight,  0.020);
#[rustfmt::skip] kuhn!(PluribusSampling, AsymmetricRegret, ConstantWeight,     0.020);
#[rustfmt::skip] kuhn!(PluribusSampling, AsymmetricRegret, LinearWeight,       0.020);
#[rustfmt::skip] kuhn!(PluribusSampling, AsymmetricRegret, QuadraticWeight,    0.035);
#[rustfmt::skip] kuhn!(PluribusSampling, AsymmetricRegret, ExponentialWeight,  0.035);
#[rustfmt::skip] kuhn!(PluribusSampling, DiscountedRegret, ConstantWeight,     0.020);
#[rustfmt::skip] kuhn!(PluribusSampling, DiscountedRegret, LinearWeight,       0.020);
#[rustfmt::skip] kuhn!(PluribusSampling, DiscountedRegret, QuadraticWeight,    0.020);
#[rustfmt::skip] kuhn!(PluribusSampling, DiscountedRegret, ExponentialWeight,  0.020);

const N16: usize = 1 << 16;

type Blueprint = Tabular<KuhnEncoder, FlooredRegret, LinearWeight, ExternalSampling, 1>;

impl KuhnEncoder {
    /// A solve of the decision after `played`, from the ranges a blueprint's play leaves.
    fn resolve<'blueprint, S>(
        blueprint: &'blueprint S,
        played: &[KuhnEdge],
    ) -> SubgameSolver<Trained<'blueprint, Self, S::P>, 1>
    where
        S: Grower<F = KuhnInfo, N = Self, P: Sync>,
    {
        let root = KuhnGame::root();
        let hero = played.iter().fold(root, |game, edge| game.apply(*edge)).turn();
        let ref line = Line::new(hero, root, played.iter().copied());
        SubgameSolver::new(
            Trained::from(blueprint),
            Entry::cut(line, played.len()),
            [0, 1]
                .map(KuhnTurn::Player)
                .map(|turn| Range(turn, Self.posterior(blueprint.profile(), line, turn))),
            Seed::from(0),
        )
    }
}

impl Info {
    fn subpolicy<P>(profile: &P, rank: Rank, node: History, edge: KuhnEdge) -> mccfr::units::Probability
    where
        P: Profile<F = DepthInfo<KuhnInfo, 1>>,
    {
        let info = Self::view(rank, node);
        profile.averaged_policy(
            &DepthInfo::<KuhnInfo, 1>::new(DepthPublic::Game(info.public()), info.secret()),
            &DepthEdge::Game(edge),
        )
    }

    #[rustfmt::skip]
    fn subgame_nash<P>(profile: &P)
    where
        P: Profile<F = DepthInfo<KuhnInfo, 1>>,
    {
        assert!(Self::subpolicy(profile, Rank::K, History::Bet,      KuhnEdge::Call)  > 0.90,  "K|B  should call");
        assert!(Self::subpolicy(profile, Rank::K, History::CheckBet, KuhnEdge::Call)  > 0.90,  "K|XB should call");
    }
}

macro_rules! subgame {
    ($S:ident, $R:ident, $W:ident) => {
        paste::paste! {
            #[test]
            fn [<subgame_ $S:lower _ $R:lower _ $W:lower>]() {
                let ref blueprint = Tabular::<KuhnEncoder, $R, $W, $S, 1>::default().solve(N18);
                Info::subgame_nash(KuhnEncoder::resolve(blueprint, &[]).solve(N16).profile());
            }
        }
    };
}

#[rustfmt::skip] subgame!(ExternalSampling, FlooredRegret,    LinearWeight);
#[rustfmt::skip] subgame!(ExternalSampling, DiscountedRegret,   LinearWeight);
#[rustfmt::skip] subgame!(ExternalSampling, AsymmetricRegret, LinearWeight);
#[rustfmt::skip] subgame!(PrunableSampling, FlooredRegret,    LinearWeight);
#[rustfmt::skip] subgame!(PluribusSampling, FlooredRegret,    LinearWeight);

/// Entering a hand partway keeps what the blueprint knew at the start of it.
#[test]
fn subgames_after_play_keep_nash() {
    let ref blueprint = Blueprint::default().solve(N18);
    [
        [KuhnEdge::Check].as_slice(),
        [KuhnEdge::Bet].as_slice(),
        [KuhnEdge::Check, KuhnEdge::Bet].as_slice(),
    ]
    .into_iter()
    .map(|played| KuhnEncoder::resolve(blueprint, played).solve(N16))
    .inspect(|solver| assert!(solver.profile().sum_regret() / (SubgameHyperParams::get().batch() as f32) < 0.01))
    .for_each(|solver| Info::subgame_nash(solver.profile()));
}

// lint:allow(test-ignore) a convergence sweep, run by hand
#[test]
#[ignore = "slow: convergence curve sweep"]
fn subgame_convergence_curve() {
    let ref weak = Blueprint::default().solve(1 << 8);
    let ref strong = Blueprint::default().solve(N18);
    let mut err = std::io::stderr().lock();
    writeln!(err, "\n=== blueprint exploitability ===").expect("stderr");
    writeln!(err, "  weak   (2^8):  {:.6}", Grower::exploitability(weak)).expect("stderr");
    writeln!(err, "  strong (2^18): {:.6}", Grower::exploitability(strong)).expect("stderr");
    writeln!(err, "\n=== subgame on WEAK blueprint: regret curve ===").expect("stderr");
    writeln!(err, "{:>8} {:>12}", "iter", "regret").expect("stderr");
    writeln!(err, "{:>8} {:>12}", "----", "------").expect("stderr");
    let mut solver = KuhnEncoder::resolve(weak, &[]);
    for i in 1..=N16 {
        solver.step();
        if i.is_power_of_two() {
            writeln!(err, "{:>8} {:>12.6}", i, solver.profile().sum_regret()).expect("stderr");
        }
    }
    let profile = solver.profile();
    writeln!(err, "\n=== final subgame policies ===").expect("stderr");
    writeln!(err, "{:>6} {:>10} {:>6} {:>10} {:>10}", "rank", "node", "edge", "subgame", "nash").expect("stderr");
    writeln!(err, "{:>6} {:>10} {:>6} {:>10} {:>10}", "----", "----", "----", "-------", "----").expect("stderr");
    for rank in [Rank::J, Rank::Q, Rank::K] {
        for node in [History::Open, History::Check, History::Bet, History::CheckBet] {
            let info = Info::view(rank, node);
            for edge in info.menu() {
                writeln!(
                    err,
                    "{:>6} {:>10} {:>6} {:>10.4} {:>10.4}",
                    rank,
                    format!("{node:?}"),
                    edge,
                    Info::subpolicy(profile, rank, node, edge),
                    strong.profile().averaged_policy(&info, &edge),
                )
                .expect("stderr");
            }
        }
    }
    let regret = profile.sum_regret() / SubgameHyperParams::get().batch() as mccfr::units::Utility;
    assert!(regret < 0.001, "subgame regret {regret:.6} >= 0.001");
    Info::subgame_nash(profile);
}

/// A dealt hand is one of the range's, and never a card the other player holds.
#[test]
fn restrict_deals_from_the_range() {
    let ref mut rng = rand::rng();
    let root = KuhnGame::root();
    let villain = KuhnTurn::Player(1);
    [Rank::J, Rank::Q, Rank::K].into_iter().for_each(|rank| {
        let game = KuhnEncoder.restrict(&root, &Range(villain, Posterior::default().add(rank, 1.0)), rng);
        assert_ne!(game.hole_card(0), game.hole_card(1));
        assert_eq!(game.hole_rank(1), rank);
    });
}

/// With no mass on any secret, any hand will do.
#[test]
fn restrict_survives_an_empty_range() {
    let game =
        KuhnEncoder.restrict(&KuhnGame::root(), &Range(KuhnTurn::Player(1), Posterior::default()), &mut rand::rng());
    assert_ne!(game.hole_card(0), game.hole_card(1));
}
