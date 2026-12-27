//! Horizons on a toy game: who picks, in what order, and what the picks are worth.

mod mini;

use crate::depth::tests::mini::*;
use crate::*;
use mccfr::*;

const D: usize = 4;

#[test]
fn info_count_matches_choices() {
    let info = MiniInfo::<2>::from(MiniGame::default());
    assert_eq!(CfrPublic::count(&info), CfrInfo::menu(&info).count());
    [DepthPublic::<_, D>::Game(info), DepthPublic::Pick(info, 0)]
        .iter()
        .for_each(|x| assert_eq!(x.count(), x.menu().count(), "{x:?}"));
}

/// A pick sits where the base game awaits a deal, and must belong to a player: read as chance, it
/// would be drawn at random and never trained.
#[test]
fn everyone_picks_and_the_walker_goes_last() {
    let pick = DepthEdge::Pick(Continuation::from(0));
    (0..3).for_each(|walker| {
        let ref order = std::iter::successors(Some(MiniGame::<3>::horizon::<D>(walker)), |game| Some(game.apply(pick)))
            .take(3)
            .map(|game| game.picker().expect("a pick"))
            .collect::<Vec<_>>();
        assert_eq!(order.last(), Some(&walker));
        assert!((0..3).all(|seat| order.contains(&seat)), "{order:?}");
    });
}

#[test]
fn only_the_walker_is_priced() {
    let settled = MiniGame::<2>::horizon::<D>(1)
        .apply(DepthEdge::Pick(Continuation::from(0)))
        .stake(Payoffs::tabulate(|reply| reply.index() as f32))
        .apply(DepthEdge::Pick(Continuation::from(3)));
    assert!(settled.turn().is_terminal());
    assert_eq!(settled.payoff(MiniTurn::Seat(1)), 3.0);
}

#[test]
fn a_solve_stops_at_the_deal_it_was_told_to() {
    let deepest = |deals| {
        MiniEncoder::<2>::solver([])
            .through(deals)
            .tree(0)
            .all()
            .map(|node| node.game().inner().street())
            .max()
    };
    assert_eq!(deepest(0), Some(0));
    assert_eq!(deepest(1), Some(1));
}

/// Each player's own best pick is found whatever the others get, so nothing assumes that one
/// player's gain is another's loss, or that there are two.
#[test]
fn three_players_each_learn_their_own_pick() {
    let solver = MiniEncoder::<3>::solver([]).solve(1 << 12);
    let public = MiniInfo::from((0..3).fold(MiniGame::default(), |game, _| game.apply(MiniEdge::Bet)));
    (0..3).for_each(|seat| {
        let policy = solver.profile().averaged_policy(
            &DepthInfo::<MiniInfo<3>, D>::new(DepthPublic::Pick(public, seat), ()),
            &DepthEdge::Pick(Continuation::from(3)),
        );
        assert!(policy > 0.9, "seat {seat} picks its best {policy:.3} of the time");
    });
}

#[test]
fn a_harvest_needs_a_visit() {
    let solver = MiniEncoder::<2>::solver([MiniEdge::Bet]);
    assert!(solver.harvest(()).is_none());
    let harvest = solver.solve(1 << 8).harvest(()).expect("the decision is in every tree");
    assert_eq!(harvest.iter().count(), 2);
}

/// The line really played gets half the draws at least, down to the decision the solve is for.
#[test]
fn sampling_keeps_to_the_line_played() {
    let solver = MiniEncoder::<3>::solver([MiniEdge::Bet, MiniEdge::Check]).solve(1 << 10);
    let info = |game| DepthInfo::<MiniInfo<3>, D>::new(DepthPublic::Game(MiniInfo::from(game)), ());
    let root = MiniGame::default();
    [(root, MiniEdge::Bet), (root.apply(MiniEdge::Bet), MiniEdge::Check)]
        .into_iter()
        .for_each(|(game, edge)| {
            let ref info = info(game);
            let taken = solver.profile().sampling_mass(info, &DepthEdge::Game(edge));
            info.menu()
                .for_each(|ref other| assert!(taken >= solver.profile().sampling_mass(info, other)));
        });
}
