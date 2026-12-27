use super::super::*;
use deuce::*;
use kicker::*;

#[test]
fn pair_triangular_roundtrip() {
    for k in [10, 50, 100] {
        for i in 0..k {
            for j in (i + 1)..k {
                let pair = Pair::new(Street::Flop, i, j);
                let (ri, rj) = pair.indices();
                assert_eq!((i, j), (ri, rj), "roundtrip failed for ({i}, {j})");
            }
        }
    }
}

#[test]
fn pair_abstractions_roundtrip() {
    let street = Street::Flop;
    let a = Abstraction::from((street, 5));
    let b = Abstraction::from((street, 10));
    let pair = Pair::from((&a, &b));
    let (ra, rb) = pair.abstractions();
    assert_eq!(a, ra);
    assert_eq!(b, rb);
}

/// The river's distance is the difference in equity, so it leaves the table to the other streets.
#[test]
fn the_river_has_no_distances_to_save() {
    assert_eq!(
        Artifacts::from(Lookup::from(std::collections::BTreeMap::new()))
            .metric()
            .into_iter()
            .count(),
        0
    );
}
