use super::super::abstraction::*;
use deuce::*;
use pokerkit::Arbitrary;
use pokerkit::*;

#[test]
fn is_quantize_inverse_floatize() {
    for p in (0..=100u8).map(|x| Probability::from(x) / 100.) {
        let q = Abstraction::quantize(p);
        let f = Abstraction::floatize(q);
        assert!((p - f).abs() < 1. / Numeric::count(Abstraction::N));
    }
}

#[test]
fn is_floatize_inverse_quantize() {
    for q in 0..=Abstraction::N {
        let p = Abstraction::floatize(q);
        let i = Abstraction::quantize(p);
        assert_eq!(q, i);
    }
}

#[test]
fn bijective_u16_random() {
    let random = Abstraction::random();
    assert_eq!(random, Abstraction::from(u16::from(random)));
}

#[test]
fn bijective_u16_equity() {
    let equity = Abstraction::from(Observation::from(Street::Rive).equity());
    assert_eq!(equity, Abstraction::from(u16::from(equity)));
}

#[test]
fn bijective_str() {
    let abs = Abstraction::random();
    let str = format!("{abs}");
    assert_eq!(abs, Abstraction::try_from(str.as_str()).unwrap());
}

#[test]
fn street_index_roundtrip() {
    for street in Street::all() {
        for i in 0..street.n_abstractions() {
            let abs = Abstraction::from((street, i));
            assert_eq!(abs.street(), street);
            assert_eq!(abs.index(), i);
        }
    }
}
