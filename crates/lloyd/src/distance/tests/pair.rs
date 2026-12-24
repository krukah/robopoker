use super::super::pair::*;
use deuce::*;
use kicker::*;

#[test]
fn bijective_pair_abstractions() {
    for street in Street::all() {
        let k = street.n_abstractions();
        for i in 0..k {
            for j in (i + 1)..k {
                let a = Abstraction::from((street, i));
                let b = Abstraction::from((street, j));
                let pair = Pair::from((&a, &b));
                let (lo, hi) = pair.abstractions();
                assert_eq!(lo, a);
                assert_eq!(hi, b);
            }
        }
    }
}

#[test]
fn bijective_abstractions_pair() {
    for street in Street::all() {
        let k = street.n_abstractions();
        for i in 0..k {
            for j in (i + 1)..k {
                let a = Abstraction::from((street, i));
                let b = Abstraction::from((street, j));
                let pair = Pair::from((&a, &b));
                let (lo, hi) = pair.abstractions();
                let roundtrip = Pair::from((&lo, &hi));
                assert_eq!(pair, roundtrip);
            }
        }
    }
}

#[test]
fn bijective_pair_abstractions_symmetry() {
    for street in Street::all() {
        let k = street.n_abstractions();
        for i in 0..k {
            for j in (i + 1)..k {
                let a = Abstraction::from((street, i));
                let b = Abstraction::from((street, j));
                let pair_ab = Pair::from((&a, &b));
                let pair_ba = Pair::from((&b, &a));
                assert_eq!(pair_ab, pair_ba);
            }
        }
    }
}

#[test]
fn pair_street_preserved() {
    for street in Street::all() {
        let k = street.n_abstractions();
        for i in 0..k {
            for j in (i + 1)..k {
                let pair = Pair::new(street, i, j);
                assert_eq!(pair.street(), street);
                let (lo, hi) = pair.abstractions();
                assert_eq!(lo.street(), street);
                assert_eq!(hi.street(), street);
            }
        }
    }
}

#[test]
fn split_merge_roundtrip() {
    for j in 1..256 {
        for i in 0..j {
            let t = Pair::merge(i, j);
            let (ii, jj) = Pair::split(t);
            assert_eq!((i, j), (ii, jj));
        }
    }
}

#[test]
fn merge_split_roundtrip() {
    for t in 0..32768 {
        let (i, j) = Pair::split(t);
        let tt = Pair::merge(i, j);
        assert_eq!(t, tt);
    }
}
