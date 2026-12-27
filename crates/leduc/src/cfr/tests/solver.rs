/// Convergence tests at 2^18 iterations.
use crate::*;
use mccfr::*;
use std::io::Write;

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

/// `apply` lands bit-identical to folding one update at a time, fed the same batch every step.
macro_rules! equivalence {
    ($name:ident, $encoder:ty, $batch:expr) => {
        #[test]
        fn $name() {
            let mut fast = Tabular::<$encoder, LinearRegret, LinearWeight, ExternalSampling, $batch>::default();
            let mut slow = Tabular::<$encoder, LinearRegret, LinearWeight, ExternalSampling, $batch>::default();
            for _ in 0..64 {
                let updates = slow.batch();
                fast.apply(updates.clone());
                for update in updates {
                    slow.apply(Batch::from(vec![vec![update]]));
                }
                fast.advance();
                slow.advance();
                assert_eq!(fast.profile().bits(), slow.profile().bits());
            }
        }
    };
}

/// An info set that waits many epochs between its visits discounts its regret no differently.
#[test]
fn regret_counts_visits_and_not_epochs() {
    let updates = Tabular::<LeducEncoder, LinearRegret, LinearWeight, ExternalSampling, 1>::default().batch();
    let ref run = updates.grouped()[..1];
    let regrets = |epochs: [usize; 4]| {
        epochs
            .into_iter()
            .fold(Table::default(), |table, epoch| {
                Shard::new(*run[0].info(), table, run)
                    .fold::<LinearRegret, LinearWeight>(epoch)
                    .into_table()
            })
            .encounters()
            .map(Encounter::regret)
            .collect::<Vec<_>>()
    };
    assert_eq!(regrets([0, 1, 2, 3]), regrets([0, 1 << 10, 1 << 20, 1 << 30]));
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
