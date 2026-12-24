use super::super::observation::*;
#[cfg(not(feature = "shortdeck"))]
use crate::*;
use pokerkit::Arbitrary;

#[test]
fn bijective_i64() {
    let random = Observation::random();
    assert_eq!(random, Observation::from(i64::from(random)));
}

/// Counts assume the full 52-card deck.
#[cfg(not(feature = "shortdeck"))]
#[test]
fn opponents_count() {
    assert_eq!(Observation::from(Street::Rive).opponents().count(), 0990); // C(45, 2)
    assert_eq!(Observation::from(Street::Turn).opponents().count(), 1035); // C(46, 2)
    assert_eq!(Observation::from(Street::Flop).opponents().count(), 1081); // C(47, 2)
    assert_eq!(Observation::from(Street::Pref).opponents().count(), 1225); // C(50, 2)
}
