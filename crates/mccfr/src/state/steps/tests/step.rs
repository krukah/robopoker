use super::super::step::*;
use super::super::*;
use crate::state::tests::fixture::E;

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct T(u8);

#[test]
fn descent_accessors() {
    let d = Descent(T(7), E(1));
    assert_eq!(d.node(), T(7));
    assert_eq!(d.edge(), E(1));
}

#[test]
fn ascent_accessors() {
    let a = Ascent(E(1), T(7));
    assert_eq!(a.node(), T(7));
    assert_eq!(a.edge(), E(1));
}

#[test]
fn edges_projection_direction_blind() {
    let descents = vec![Descent(T(0), E(1)), Descent(T(1), E(2))];
    let ascents = vec![Ascent(E(1), T(0)), Ascent(E(2), T(1))];
    let from_desc: Vec<E> = descents.edges().collect();
    let from_asc: Vec<E> = ascents.edges().collect();
    assert_eq!(from_desc, vec![E(1), E(2)]);
    assert_eq!(from_asc, vec![E(1), E(2)]);
}
