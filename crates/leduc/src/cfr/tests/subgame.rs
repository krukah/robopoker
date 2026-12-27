//! The stack live play solves with, `Exact<Nest<Trained<_>>>`, held against exact action values.

use super::audit::*;
use crate::*;
use exact::*;
use mccfr::*;
use subgame::*;

const SOLVE: usize = 1 << 13;
const HANDS: [Card; 3] = [Card::ALL[0], Card::ALL[2], Card::ALL[4]];
const FACING: [&[LeducEdge]; 3] = [
    &[LeducEdge::Raise],
    &[LeducEdge::Check, LeducEdge::Raise],
    &[LeducEdge::Raise, LeducEdge::Raise],
];

/// Re-solves keep the blueprint's shape: K never folds, and the weaker the card the more it
/// folds. A deal valued as a leaf, from the last actor's seat, broke both.
#[test]
fn folds_by_strength() {
    let blueprint = Audit::converged();
    let folds =
        HANDS.map(|hero| Audit::new(blueprint, FACING[0], hero).resolve::<ByBucket>(None, SOLVE)[&LeducEdge::Fold]);
    assert!(folds[2] < 0.02, "K folds {:.2}", folds[2]);
    assert!(folds[0] > folds[1] && folds[1] + 0.01 > folds[2], "folds not monotone in strength: {folds:?}");
}

/// Drawn uniformly instead of by reach, the villain folds enough that J bluffs.
#[test]
fn draws_villain_by_reach() {
    let blueprint = Audit::converged();
    let raises = Audit::new(blueprint, FACING[0], HANDS[0]).resolve::<ByBucket>(None, SOLVE)[&LeducEdge::Raise];
    assert!(raises < 0.15, "J raises {raises:.2}");
}

/// A nested solve lets the villain adapt, so it mixes as the blueprint does where the values, which
/// hold the villain still, name one best action.
#[test]
fn every_stack_keeps_up_with_the_blueprint() {
    let blueprint = Audit::converged();
    FACING
        .into_iter()
        .flat_map(|played| HANDS.map(|hero| Audit::new(blueprint, played, hero)))
        .for_each(|audit| {
            [
                ("on-tree", audit.resolve::<ByBucket>(None, SOLVE)),
                ("nested", audit.resolve::<ByBucket>(Some(()), SOLVE)),
                ("nested by hand", audit.resolve::<ByHand>(Some(()), SOLVE)),
            ]
            .into_iter()
            .for_each(|(stack, ref mix)| {
                let (loss, line) = (audit.loss(mix) - audit.loss(&audit.trained()), audit.line().edges());
                assert!(loss < 0.05, "{stack} gives up {loss:.3} with {} after {line:?}: {mix:?}", audit.hand());
            });
        });
}

/// Solved through the next deal to the end of the hand, nothing is left for the blueprint to price.
#[test]
fn a_solve_can_go_through_the_deal() {
    let blueprint = Audit::converged();
    let audit = Audit::new(blueprint, FACING[0], HANDS[2]);
    let solver = SubgameSolver::<_, 1>::new(
        Trained::from(blueprint),
        Entry::cut(audit.line(), 1),
        [0, 1]
            .map(LeducTurn::Player)
            .map(|turn| Range(turn, LeducEncoder.posterior(blueprint.profile(), audit.line(), turn))),
        Seed::from(0),
    )
    .through(1)
    .solve(SOLVE);
    assert!(solver.tree(0).all().all(|node| node.game().picker().is_none()));
    let folds = solver
        .harvest(audit.hand().rank())
        .expect("a visit")
        .iter()
        .find(|reaped| reaped.edge() == LeducEdge::Fold)
        .map(Reaped::policy)
        .expect("a fold is on the menu");
    assert!(folds < 0.05, "K folds {folds:.2}");
}

#[test]
#[should_panic(expected = "does not hold past 0 deals")]
fn sighted_hands_end_at_the_deal() {
    let ref blueprint = Blueprint::default();
    let _ = Audit::new(blueprint, FACING[0], HANDS[0])
        .stack::<ByBucket>(None, 0)
        .through(1);
}

#[test]
fn a_seed_settles_the_solve() {
    let ref blueprint = Blueprint::default().solve(1 << 12);
    let audit = Audit::new(blueprint, FACING[0], HANDS[1]);
    let bits = |seed| {
        let solver = audit.stack::<ByBucket>(Some(()), seed).solve(1 << 10);
        solver
            .harvest(solver.source().sight(audit.hand()))
            .expect("a visit")
            .iter()
            .map(|reaped| (reaped.policy().to_bits(), reaped.value().to_bits(), reaped.regret().to_bits()))
            .collect::<Vec<_>>()
    };
    assert_eq!(bits(7), bits(7));
    assert_ne!(bits(7), bits(8));
}

#[test]
fn an_unvisited_decision_says_so() {
    let ref blueprint = Blueprint::default();
    let audit = Audit::new(blueprint, FACING[0], HANDS[0]);
    let solver = audit.stack::<ByBucket>(Some(()), 0);
    assert!(solver.harvest(solver.source().sight(audit.hand())).is_none());
}

// lint:allow(test-ignore) prints a diagnostic table, run by hand
/// Per spot and hero card: exact action values, the blueprint's policy, and the re-solves.
#[test]
#[ignore = "diagnostic: prints the re-solve table"]
#[allow(clippy::print_stdout)]
fn resolve_table() {
    let blueprint = Audit::converged();
    println!("blueprint exploitability {:.4}", blueprint.exploitability());
    for played in FACING {
        println!("\n== facing {}", played.iter().map(ToString::to_string).collect::<String>());
        for hero in HANDS {
            let audit = Audit::new(blueprint, played, hero);
            println!("{:?}  exact     {:+.2?}", hero.rank(), audit.exact());
            println!("    blueprint {:.2?}", audit.trained());
            println!("    on-tree   {:.2?}", audit.resolve::<ByBucket>(None, SOLVE));
            println!("    nested    {:.2?}", audit.resolve::<ByBucket>(Some(()), SOLVE));
        }
    }
}
