//! Nesting on a toy [`Augmentable`] game, with no blueprint, no database and no poker.

mod toy;

use crate::*;
use mccfr::*;
use subgame::*;
use toy::*;

const OFF: i32 = 50;
const BET: NestEdge<ToyEdge, i32> = NestEdge::Game(ToyEdge::Bet);
const CHECK: NestEdge<ToyEdge, i32> = NestEdge::Game(ToyEdge::Check);

#[test]
fn edges_read_as_their_canonical_selves() {
    let (game, off) = (NestEdge::<_, i32>::Game(ToyEdge::Check), NestEdge::Off(OFF));
    assert_eq!((game.game(), game.off()), (Some(ToyEdge::Check), None));
    assert_eq!((off.game(), off.off()), (None, Some(OFF)));
    assert_eq!(off.canonical::<ToyGame>(), ToyEdge::Bet);
    assert_eq!(CfrEdge::default_regret(&off), 0.0);
}

/// Each off-tree action is on the menu where it was taken, and only for who got there the same way.
#[test]
fn an_off_tree_action_is_offered_where_it_was_taken() {
    let line = [BET, NestEdge::Off(OFF), CHECK, NestEdge::Off(1)];
    let offer = |path: &[_]| ToyEncoder::label(&line, path).menu().find_map(NestEdge::off);
    assert_eq!(offer(&[]), None);
    assert_eq!(offer(&line[..1]), Some(OFF));
    assert_eq!(offer(&line[..2]), None);
    assert_eq!(offer(&line[..3]), Some(1));
    assert_eq!(offer(&line), None);
    assert_eq!(offer(&[CHECK]), None);
    assert_eq!(offer(&[BET, BET, CHECK]), None);
}

/// An action near enough its stand-in is what the stand-in was, but for its real size.
#[test]
fn a_near_action_takes_the_place_of_its_standin() {
    let menu = |off| ToyEncoder::label(&[NestEdge::Off(off)], &[]).menu().collect::<Vec<_>>();
    assert!(menu(OFF).contains(&BET) && menu(OFF).contains(&NestEdge::Off(OFF)));
    assert!(!menu(2).contains(&BET) && menu(2).contains(&NestEdge::Off(2)));
}

#[test]
fn info_count_matches_choices() {
    [(OFF, &[][..]), (2, &[]), (OFF, &[NestEdge::Off(OFF)])]
        .map(|(off, path)| ToyEncoder::label(&[NestEdge::Off(off)], path))
        .iter()
        .for_each(|x| assert_eq!(x.count(), x.menu().count(), "{x:?}"));
}

/// A stand-in the size of the bet it stands for leaves the same pot, and is still another way there.
#[test]
fn an_off_tree_action_is_not_its_standin() {
    let line = [NestEdge::Off(1)];
    let (off, standin) = (ToyEncoder::label(&line, &line), ToyEncoder::label(&line, &[BET]));
    assert_eq!(off.real(), standin.real());
    assert_ne!(off, standin);
}

/// Past the detour the chips are the real ones, and the blueprint hears of the stand-in's.
#[test]
fn the_blueprint_is_told_of_the_standin() {
    let line = [NestEdge::Off(OFF), BET];
    let after = ToyGame::entry(&line).line().head();
    let root = ToyGame::default();
    assert_eq!(*after.twin().real(), root.augment(OFF).apply(ToyEdge::Bet));
    assert_eq!(*after.twin().told(), root.apply(ToyEdge::Bet).apply(ToyEdge::Bet));
    let info = NestInfo::<ToyInfo, i32>::new(ToyEncoder::label(&line, &line), ());
    assert_eq!(NestLens::<ToyInfo>::info(info), ToyInfo::from(*after.twin().told()));
    assert_eq!(info.public().real(), ToyInfo::from(*after.twin().real()));
}

/// An action that ends the hand has nothing in common with a stand-in that does not.
#[test]
fn twins_part_when_their_turns_do() {
    let over = ToyGame::entry(&[NestEdge::Off(100)]).line().head();
    assert!(over.turn().is_terminal());
    assert!(over.twin().retold().is_none());
}
