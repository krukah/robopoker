use super::super::observation_iter::*;
use crate::*;

#[test]
fn n_pref() {
    let street = Street::Pref;
    let iter = ObservationIterator::from(street);
    assert_eq!(iter.combinations(), street.n_observations());
    assert_eq!(iter.combinations(), iter.count());
}

#[test]
fn n_flop() {
    let street = Street::Flop;
    let iter = ObservationIterator::from(street);
    assert_eq!(iter.combinations(), street.n_observations());
    assert_eq!(iter.combinations(), iter.count());
}

#[test]
fn n_turn() {
    let street = Street::Turn;
    let iter = ObservationIterator::from(street);
    assert_eq!(iter.combinations(), street.n_observations());
    assert_eq!(iter.combinations(), iter.count());
}

#[test]
fn n_rive() {
    let street = Street::Rive;
    let iter = ObservationIterator::from(street);
    assert_eq!(iter.combinations(), street.n_observations());
    assert_eq!(iter.combinations(), iter.count());
}
