use super::super::isomorphism_iter::*;
use crate::*;

#[test]
fn n_pref() {
    let pref = Street::Pref;
    let iter = IsomorphismIterator::from(pref);
    assert_eq!(iter.count(), pref.n_isomorphisms());
}

#[test]
fn n_flop() {
    let flop = Street::Flop;
    let iter = IsomorphismIterator::from(flop);
    assert_eq!(iter.count(), flop.n_isomorphisms());
}

#[test]
fn n_turn() {
    let turn = Street::Turn;
    let iter = IsomorphismIterator::from(turn);
    assert_eq!(iter.count(), turn.n_isomorphisms());
}

// lint:allow(test-ignore) enumerates every river, over a minute
#[test]
#[ignore = "slow: exhaustive iteration"]
fn n_rive() {
    let rive = Street::Rive;
    let iter = IsomorphismIterator::from(rive);
    assert_eq!(iter.count(), rive.n_isomorphisms());
}
