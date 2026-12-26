/// The rules of standard Leduc: two bets a round, held to counts of the full tree.
use crate::*;
use mccfr::*;
use pokerkit::*;

/// The whole game, expanded from before the hole cards.
trait Full {
    fn leaves(self) -> Vec<LeducGame>;
    fn tree() -> Tree<LeducInfo>;
    fn best_response<P>(profile: &P, hero: LeducTurn) -> Utility
    where
        P: Profile<F = LeducInfo>;
}

impl Full for LeducGame {
    /// Every terminal state under every deal.
    fn leaves(self) -> Vec<LeducGame> {
        match self.turn() {
            LeducTurn::Terminal => vec![self],
            LeducTurn::Chance => self
                .deals()
                .map(LeducEdge::Deal)
                .flat_map(|e| self.apply(e).leaves())
                .collect(),
            LeducTurn::Player(_) => {
                let (r1, r2) = self.spots();
                r2.unwrap_or(r1)
                    .menu()
                    .iter()
                    .flat_map(|e| self.apply(*e).leaves())
                    .collect()
            }
        }
    }

    /// A fully expanded tree, as exploitability builds it.
    fn tree() -> Tree<LeducInfo> {
        let solver = Tabular::<LeducEncoder, FlooredRegret, LinearWeight, ExternalSampling, 1>::default();
        TreeBuilder::<_, _, VanillaSampling>::new(
            solver.encoder(),
            solver.profile(),
            LeducGame::exploitability_root(),
            0,
        )
        .build()
    }

    /// A best response for `hero`, built from the deepest infosets up so each choice
    /// sees the response below it. Every action lengthens the public history.
    fn best_response<P>(profile: &P, hero: LeducTurn) -> Utility
    where
        P: Profile<F = LeducInfo>,
    {
        let partition = Self::tree().partition();
        let mut sets = partition
            .iter()
            .filter(|(_, set)| set.head().game().turn() == hero)
            .collect::<Vec<_>>();
        sets.sort_by_key(|(info, _)| std::cmp::Reverse(info.public().subgame().count()));
        let mut response = std::collections::HashMap::new();
        for (info, set) in sets {
            let value = |edge: &LeducEdge| -> Utility {
                set.span()
                    .filter_map(|node| node.step(edge))
                    .map(|child| {
                        profile.external_reach(&child, hero) * profile.response_payoff(&child, hero, &response)
                    })
                    .sum()
            };
            let edge = info
                .menu()
                .max_by(|a, b| value(a).total_cmp(&value(b)))
                .expect("a menu");
            response.insert(*info, edge);
        }
        let set = partition.values().next().expect("a partition");
        profile.response_payoff(&set.tree().at(0.into()), hero, &response)
    }
}

#[test]
fn spot_menus() {
    let (open, faced, capped) = (
        vec![LeducEdge::Check, LeducEdge::Raise],
        vec![LeducEdge::Fold, LeducEdge::Call, LeducEdge::Raise],
        vec![LeducEdge::Fold, LeducEdge::Call],
    );
    assert_eq!(Spot::Open.menu(), open);
    assert_eq!(Spot::Check.menu(), open);
    assert_eq!(Spot::Bet.menu(), faced);
    assert_eq!(Spot::CheckBet.menu(), faced);
    assert_eq!(Spot::BetRaise.menu(), capped);
    assert_eq!(Spot::CheckBetRaise.menu(), capped);
}

/// Player 0 opens both rounds, and the bet and raise alternate actors.
#[test]
fn spot_actors() {
    let root = LeducGame::all_roots().next().expect("a deal");
    let line = [LeducEdge::Check, LeducEdge::Raise, LeducEdge::Raise, LeducEdge::Call];
    let mut river = root;
    let mut actors = vec![];
    for edge in line {
        actors.push(river.turn());
        river = river.apply(edge);
    }
    assert_eq!(actors, [0, 1, 0, 1].map(LeducTurn::Player));
    let board = river.deals().next().expect("a board");
    assert_eq!(river.apply(LeducEdge::Deal(board)).turn(), LeducTurn::Player(0));
}

/// Per deal, a round ends in 4 folds or 5 closes, and each close in round 1 reaches round 2.
#[test]
fn terminal_histories() {
    let n = LeducGame::exploitability_root().leaves().len();
    assert_eq!(n, 6 * 5 * (4 + 5 * 4 * 9));
}

/// Ante 1, bet and raise of 2, then bet and raise of 4.
#[test]
fn maximum_pot() {
    let max = LeducGame::exploitability_root()
        .leaves()
        .into_iter()
        .map(|game| game.payoff(LeducTurn::Player(0)).abs())
        .fold(0., Utility::max);
    assert_eq!(max, 13.);
}

/// Suit-free infosets: 96 facing one bet with three actions, 192 with two.
#[test]
fn infoset_count() {
    let tree = LeducGame::tree();
    let infos = tree
        .all()
        .filter(|node| matches!(node.game().turn(), LeducTurn::Player(_)))
        .map(|node| *node.info())
        .collect::<std::collections::BTreeSet<_>>();
    let three = infos.iter().filter(|info| info.menu().count() == 3).count();
    assert_eq!(infos.len(), 288);
    assert_eq!(three, 96);
}

/// Uniform play: player 0 loses 5/64, and the best responses gain 1709/360 between them.
#[test]
fn uniform_value() {
    let solver = Tabular::<LeducEncoder, FlooredRegret, LinearWeight, ExternalSampling, 1>::default();
    let profile = solver.profile();
    let value = profile.external_payoff(&LeducGame::tree().at(0.into()), LeducTurn::Player(0));
    assert!((value - -5. / 64.).abs() < 1e-5, "uniform value {value}");
    let gain = LeducGame::best_response(profile, LeducTurn::Player(0))
        + LeducGame::best_response(profile, LeducTurn::Player(1));
    assert!((gain - 1709. / 360.).abs() < 1e-4, "uniform exploitability {gain}");
}

// lint:allow(test-ignore) trains for over a minute, run by hand
/// Trained play nears standard Leduc's value to player 0, about -0.0856. At 2^20 iterations
/// it lands near -0.087, with the best responses gaining 0.06 to 0.08 between them.
#[test]
#[ignore = "slow: full convergence run"]
fn trained_value() {
    let solver = Tabular::<LeducEncoder, FlooredRegret, LinearWeight, ExternalSampling, 1>::default().solve(1 << 20);
    let profile = solver.profile();
    let value = profile.external_payoff(&LeducGame::tree().at(0.into()), LeducTurn::Player(0));
    let gain = LeducGame::best_response(profile, LeducTurn::Player(0))
        + LeducGame::best_response(profile, LeducTurn::Player(1));
    assert!((value - -0.0856).abs() < 0.01, "trained value {value:.5}");
    assert!(gain < 0.1, "trained exploitability {gain:.5}");
}
