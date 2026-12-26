use super::super::step::*;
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
