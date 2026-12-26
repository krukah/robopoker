/// Convergence tests at 2^18 iterations.
use crate::*;
use mccfr::*;
use std::io::Write;
use subgame::*;

const N16: usize = 1 << 16;
const N18: usize = 1 << 18;

macro_rules! leduc {
    ($S:ident, $R:ident, $W:ident, $tol:expr) => {
        paste::paste! {
            #[test]
            fn [<$S:lower _ $R:lower _ $W:lower>]() {
                let solver = Tabular::<LeducEncoder, $R, $W, $S, 1>::default().solve(N18);
                let e = Grower::exploitability(&solver);
                println!("{} + {} + {}: exploitability = {:.4}", stringify!($S), stringify!($R), stringify!($W), e);
                assert!(e < $tol, "exploitability {:.4} >= {:.3}", e, $tol);
            }
        }
    };
}

// Two bets a round put 2^18 iterations near 0.07, so the tolerance leaves headroom over that.
//                                                                  tolerance
#[rustfmt::skip] leduc!(ExternalSampling, FlooredRegret,    LinearWeight,       0.120);
#[rustfmt::skip] leduc!(ExternalSampling, DiscountedRegret,   LinearWeight,       0.180);
#[rustfmt::skip] leduc!(PrunableSampling, FlooredRegret,    LinearWeight,       0.120);

/// `apply` lands bit-identical to the serial loop it replaced, fed the same batch every step.
macro_rules! equivalence {
    ($name:ident, $encoder:ty, $batch:expr) => {
        #[test]
        fn $name() {
            let mut fast = Tabular::<$encoder, LinearRegret, LinearWeight, ExternalSampling, $batch>::default();
            let mut slow = Tabular::<$encoder, LinearRegret, LinearWeight, ExternalSampling, $batch>::default();
            for _ in 0..64 {
                let updates = slow.batch();
                fast.apply(updates.clone());
                for ref update in updates {
                    slow.update_regret(update);
                    slow.update_weight(update);
                    slow.update_payoff(update);
                    slow.update_visits(update);
                }
                fast.advance();
                slow.advance();
                assert_eq!(fast.profile().bits(), slow.profile().bits());
            }
        }
    };
}

/// Every accumulator's exact bits, keyed by info and edge.
trait Bits {
    fn bits(&self) -> std::collections::HashMap<(LeducInfo, LeducEdge), [u64; 4]>;
}

impl Bits for Book<LeducInfo> {
    fn bits(&self) -> std::collections::HashMap<(LeducInfo, LeducEdge), [u64; 4]> {
        self.encounters()
            .iter()
            .flat_map(|(info, table)| table.iter().map(move |Learned(edge, e)| ((*info, *edge), e)))
            .map(|(key, e)| {
                (
                    key,
                    [
                        e.weight().to_bits(),
                        e.regret().to_bits(),
                        u64::from(e.payoff().to_bits()),
                        e.visits(),
                    ],
                )
            })
            .collect()
    }
}

// One tree folds in place; 128 trees (~400 updates) clear `Store::SHARDED` and shard.
equivalence!(inline_apply_matches_serial, LeducEncoder, 1);
equivalence!(sharded_apply_matches_serial, LeducEncoder, 128);

#[test]
fn converged_solution() {
    let solver = Tabular::<LeducEncoder, FlooredRegret, LinearWeight, ExternalSampling, 1>::default().solve(N16);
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
            writeln!(
                out,
                "{:>22} {:>5}  avg={:.3}  inst={:.3}",
                format!("{info}"),
                format!("{edge}"),
                profile.averaged_policy(info, edge),
                profile.instant_policy(info, edge),
            )
            .expect("stdout");
        }
    }
}

// subgame tests

macro_rules! subgame {
    ($S:ident, $R:ident, $W:ident) => {
        paste::paste! {
            #[test]
            fn [<subgame_ $S:lower _ $R:lower _ $W:lower>]() {
                let ref blueprint = Tabular::<LeducEncoder, $R, $W, $S, 1>::default().solve(N18);
                let external = LeducTurn::Player(1);
                let root = LeducGame::root();
                let prior = blueprint.encoder().baseline(&root, external);
                let profile = SubGameSolver::<_, 1, _>::new(
                    blueprint,
                    Holder::new(LeducTurn::Player(0), blueprint.encoder().spectated(&root).partition()),
                    Holder::new(external, prior.partition::<2>()),
                    CfrRecall::new(vec![], root),
                )
                .solve(N16)
                .into_profile();
                let r = profile.sum_regret() / SubgameHyperParams::get().batch() as pokerkit::Utility;
                assert!(r < 0.5, "subgame sum_regret {r:.4} >= 0.5");
            }
        }
    };
}

#[rustfmt::skip] subgame!(ExternalSampling, FlooredRegret,  LinearWeight);
#[rustfmt::skip] subgame!(ExternalSampling, DiscountedRegret, LinearWeight);
#[rustfmt::skip] subgame!(PrunableSampling, FlooredRegret,  LinearWeight);

/// Subgame with prefix replaying P0's check converges.
#[test]
fn subgame_after_check() {
    let ref blueprint = Tabular::<LeducEncoder, FlooredRegret, LinearWeight, ExternalSampling, 1>::default().solve(N18);
    let external = LeducTurn::Player(0);
    let root = LeducGame::root();
    let entry = root.apply(LeducEdge::Check);
    let prior = blueprint.encoder().baseline(&entry, external);
    let profile = SubGameSolver::<_, 1, _>::new(
        blueprint,
        Holder::new(LeducTurn::Player(1), blueprint.encoder().spectated(&root).partition()),
        Holder::new(external, prior.partition::<2>()),
        CfrRecall::new(Replay::<LeducGame>::trace([LeducEdge::Check]), entry),
    )
    .solve(N16)
    .into_profile();
    let r = profile.sum_regret() / SubgameHyperParams::get().batch() as pokerkit::Utility;
    assert!(r < 0.5, "subgame after check sum_regret {r:.4} >= 0.5");
}

/// Subgame with prefix replaying P0's raise converges.
#[test]
fn subgame_after_raise() {
    let ref blueprint = Tabular::<LeducEncoder, FlooredRegret, LinearWeight, ExternalSampling, 1>::default().solve(N18);
    let external = LeducTurn::Player(0);
    let root = LeducGame::root();
    let entry = root.apply(LeducEdge::Raise);
    let prior = blueprint.encoder().baseline(&entry, external);
    let profile = SubGameSolver::<_, 1, _>::new(
        blueprint,
        Holder::new(LeducTurn::Player(1), blueprint.encoder().spectated(&root).partition()),
        Holder::new(external, prior.partition::<2>()),
        CfrRecall::new(Replay::<LeducGame>::trace([LeducEdge::Raise]), entry),
    )
    .solve(N16)
    .into_profile();
    let r = profile.sum_regret() / SubgameHyperParams::get().batch() as pokerkit::Utility;
    assert!(r < 0.5, "subgame after raise sum_regret {r:.4} >= 0.5");
}

/// Verify restrict produces valid game states with different cards.
#[test]
fn restrict_produces_valid_deals() {
    let encoder = LeducEncoder;
    let external = LeducTurn::Player(1);
    let root = LeducGame::root();
    let holder = Holder::new(external, encoder.baseline(&root, external).partition::<2>());
    for w in 0..2 {
        let game = holder
            .stratum(World::from(w))
            .restrict(&encoder, &root, &mut rand::rng());
        assert_ne!(game.hole_card(0), game.hole_card(1));
        assert_eq!(holder.belief().world(&game.hole_rank(1)), Some(World::from(w)));
    }
}

/// Action-conditioned subgame: posterior weighted by blueprint reach.
#[test]
fn subgame_with_reach_conditioned_posterior() {
    let ref blueprint = Tabular::<LeducEncoder, FlooredRegret, LinearWeight, ExternalSampling, 1>::default().solve(N18);
    let internal = LeducTurn::Player(0);
    let external = LeducTurn::Player(1);
    let root = LeducGame::root();
    let entry = root.apply(LeducEdge::Check).apply(LeducEdge::Raise);
    let prefix = [LeducEdge::Check, LeducEdge::Raise];
    let line = Line::new(internal, root, prefix);
    let prior = blueprint.encoder().posterior(blueprint.profile(), &line, external);
    let profile = SubGameSolver::<_, 1, _>::new(
        blueprint,
        Holder::new(LeducTurn::Player(0), blueprint.encoder().spectated(&root).partition()),
        Holder::new(external, prior.partition::<2>()),
        CfrRecall::new(Replay::<LeducGame>::trace(prefix), entry),
    )
    .solve(N18)
    .into_profile();
    let regret = profile.sum_regret() / SubgameHyperParams::get().batch() as pokerkit::Utility;
    assert!(regret < 0.1, "regret {regret:.6} >= 0.1");
}

// depth-limited tests

#[test]
fn depth_limited_tree_has_front_nodes() {
    let ref blueprint = Tabular::<LeducEncoder, FlooredRegret, LinearWeight, ExternalSampling, 1>::default().solve(N18);
    let encoder = DepthEncoder::<_, 4>::new(blueprint, Prefix::default());
    let profile = View::<_, DepthLens<LeducInfo, 4>>::new(DepthSampler::<4>::blueprint(blueprint));
    let root: DepthGame<_, 4> = DepthGame::new(LeducGame::root(), LeducTurn::Player(0), LeducTurn::Player(0));
    let tree = TreeBuilder::<_, _, ExternalSampling>::new(&encoder, &profile, root, 0).build();
    // Player 0 explores every action, so some line closes round 1 and reaches the frontier.
    let front = tree
        .all()
        .filter(|node| !matches!(node.game().phase(), DepthPhase::Delegate))
        .count();
    assert!(front > 0, "depth-limited tree should have front nodes among {}", tree.n());
}
