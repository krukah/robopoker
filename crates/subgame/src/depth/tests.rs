//! Integration tests for depth-limited frontier evaluation.

mod fixture;

use crate::depth::tests::fixture::*;
use crate::*;
use mccfr::*;

const D: usize = 4;

#[test]
fn info_count_matches_choices() {
    let info = MiniInfo::from(MiniGame::root());
    assert_eq!(CfrPublic::count(&info), CfrInfo::menu(&info).count());
    [
        info.game::<D>(),
        DepthInfo::<MiniInfo, D>::new(DepthPublic::Pick(info, DepthSeat::Internal), ()),
    ]
    .iter()
    .for_each(|i| assert_eq!(i.public().count(), i.menu().count(), "{i:?}"));
}

#[test]
fn leaf_encoder_produces_pick_branches_at_leaf() {
    let encoder = DepthEncoder::<_, D>::new(&MiniSolver(MiniEncoder, MiniBlueprint), Prefix::default());
    let profile = LeafMiniProfile;
    let root: DepthGame<_, D> = DepthGame::new(MiniGame::root(), MiniTurn::P0, MiniTurn::P0);
    let tree = TreeBuilder::<_, _, ExternalSampling>::new(&encoder, &profile, root, 0).build();
    assert!(tree.n() > 4, "tree should have frontier expansion: {} nodes", tree.n());
    let terminals = (0..tree.n())
        .map(|i| tree.at(petgraph::graph::NodeIndex::new(i)))
        .filter(|n| n.game().turn().is_terminal())
        .count();
    assert!(terminals > 0, "should have terminal nodes from frontier resolution");
}

/// A pick sits where the base game awaits a deal. Read as chance it would be drawn at random
/// and never trained, and with one key for both players they would train as one.
#[test]
fn frontier_picks_belong_to_their_players() {
    let encoder = DepthEncoder::<_, D>::new(&MiniSolver(MiniEncoder, MiniBlueprint), Prefix::default());
    [MiniTurn::P0, MiniTurn::P1].into_iter().for_each(|walker| {
        let root: DepthGame<_, D> = DepthGame::new(MiniGame::root(), MiniTurn::P0, walker);
        let tree = TreeBuilder::<_, _, ExternalSampling>::new(&encoder, &LeafMiniProfile, root, 0).build();
        let keys = |turn| {
            tree.all()
                .filter(|n| n.game().picker().is_some() && n.game().turn() == turn)
                .map(|n| *n.info())
                .collect::<Vec<_>>()
        };
        let (own, other) = (keys(MiniTurn::P0), keys(MiniTurn::P1));
        assert!(!own.is_empty() && !other.is_empty());
        assert!(own.iter().all(|key| !other.contains(key)));
    });
}

#[test]
fn leaf_game_phase_machine() {
    let game: DepthGame<_, D> = DepthGame::new(MiniGame::root(), MiniTurn::P0, MiniTurn::P0);
    assert!(matches!(game.phase(), DepthPhase::Delegate));
    assert_eq!(game.turn(), MiniTurn::P0);
    let g1 = game.apply(DepthEdge::Game(MiniEdge::Bet));
    assert!(matches!(g1.phase(), DepthPhase::Delegate));
    assert_eq!(g1.turn(), MiniTurn::P1);
    let g2 = g1.apply(DepthEdge::Game(MiniEdge::Check));
    assert!(g2.at_frontier(), "should be at frontier after both act");
    assert_eq!(g2.turn(), MiniTurn::P1, "the walker replies, so the other player leads");
    let conts: Vec<_> = Continuation::all::<D>().collect();
    let g3 = g2.apply(DepthEdge::Pick(conts[0]));
    assert!(matches!(g3.phase(), DepthPhase::Led(_)));
    assert_eq!(g3.turn(), MiniTurn::P0);
    let g5 = g3.stake(Payoffs::tabulate(|_| 0.5)).apply(DepthEdge::Pick(conts[1]));
    assert_eq!(g5.turn(), MiniTurn::Terminal);
    assert_eq!(g5.payoff(MiniTurn::P0), 0.5);
    assert_eq!(g5.payoff(MiniTurn::P1), -0.5);
}

#[test]
fn non_leaf_nodes_produce_game_branches() {
    let encoder = DepthEncoder::<_, D>::new(&MiniSolver(MiniEncoder, MiniBlueprint), Prefix::default());
    let profile = LeafMiniProfile;
    let root: DepthGame<_, D> = DepthGame::new(MiniGame::root(), MiniTurn::P0, MiniTurn::P0);
    let tree = TreeBuilder::<_, _, ExternalSampling>::new(&encoder, &profile, root, 0).build();
    let root_node = tree.at(petgraph::graph::NodeIndex::new(0));
    assert_eq!(root_node.width(), 2, "root should have 2 game branches");
}
