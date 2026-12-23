use super::super::isomorphism::*;
use crate::*;

#[test]
fn false_positives() {
    let observation = Observation::from(Street::Rive);
    let isomorphism = Isomorphism::from(observation);
    assert!(
        Permutation::exhaust()
            .iter()
            .map(|p| p.permute(observation))
            .map(Isomorphism::from)
            .all(|i| i == isomorphism)
    );
}

#[test]
fn false_negatives() {
    let observation = Observation::from(Street::Rive);
    let isomorphism = Isomorphism::from(observation);
    let transformed = Observation::from(isomorphism);
    assert!(
        Permutation::exhaust()
            .iter()
            .map(|p| p.permute(transformed))
            .any(|o| o == observation)
    );
}

#[test]
#[cfg(not(feature = "shortdeck"))]
fn super_symmetry() {
    let a = Isomorphism::from(Observation::from((
        Hand::try_from("2s Ks").unwrap(),
        Hand::try_from("2d 5h 8c Tc Th").unwrap(),
    )));
    let b = Isomorphism::from(Observation::from((
        Hand::try_from("2s Ks").unwrap(),
        Hand::try_from("2h 5c 8d Tc Td").unwrap(),
    )));
    assert_eq!(a, b);
}

#[test]
fn pocket_rank_symmetry() {
    let a =
        Isomorphism::from(Observation::from((Hand::try_from("Ac Ad").unwrap(), Hand::try_from("Jc Ts 5s").unwrap())));
    let b =
        Isomorphism::from(Observation::from((Hand::try_from("As Ah").unwrap(), Hand::try_from("Js Tc 5c").unwrap())));
    assert_eq!(a, b);
}

#[test]
fn public_rank_symmetry() {
    let a =
        Isomorphism::from(Observation::from((Hand::try_from("Td As").unwrap(), Hand::try_from("Ts Ks Kh").unwrap())));
    let b =
        Isomorphism::from(Observation::from((Hand::try_from("Tc Ad").unwrap(), Hand::try_from("Td Kd Kh").unwrap())));
    assert_eq!(a, b);
}

#[test]
fn offsuit_backdoor() {
    let a =
        Isomorphism::from(Observation::from((Hand::try_from("As Jh").unwrap(), Hand::try_from("Ks Js 2d").unwrap())));
    let b =
        Isomorphism::from(Observation::from((Hand::try_from("Ah Jd").unwrap(), Hand::try_from("Kh Jh 2c").unwrap())));
    assert_eq!(a, b);
}

#[test]
fn offsuit_draw() {
    let a =
        Isomorphism::from(Observation::from((Hand::try_from("As Qh").unwrap(), Hand::try_from("Ks Js 2s").unwrap())));
    let b =
        Isomorphism::from(Observation::from((Hand::try_from("Ad Qh").unwrap(), Hand::try_from("Kd Jd 2d").unwrap())));
    assert_eq!(a, b);
}

#[test]
fn monochrome() {
    let a =
        Isomorphism::from(Observation::from((Hand::try_from("Ad Kd").unwrap(), Hand::try_from("Qd Jd Td").unwrap())));
    let b =
        Isomorphism::from(Observation::from((Hand::try_from("As Ks").unwrap(), Hand::try_from("Qs Js Ts").unwrap())));
    assert_eq!(a, b);
}

#[test]
fn antichrome() {
    let a =
        Isomorphism::from(Observation::from((Hand::try_from("Ac Kc").unwrap(), Hand::try_from("Qs Js Ts").unwrap())));
    let b =
        Isomorphism::from(Observation::from((Hand::try_from("As Ks").unwrap(), Hand::try_from("Qh Jh Th").unwrap())));
    assert_eq!(a, b);
}

#[test]
fn semichrome() {
    let a =
        Isomorphism::from(Observation::from((Hand::try_from("Ac Ks").unwrap(), Hand::try_from("Qc Js Ts").unwrap())));
    let b =
        Isomorphism::from(Observation::from((Hand::try_from("Ad Kh").unwrap(), Hand::try_from("Qd Jh Th").unwrap())));
    assert_eq!(a, b);
}

#[test]
fn polychrome() {
    let a =
        Isomorphism::from(Observation::from((Hand::try_from("Ac Kd").unwrap(), Hand::try_from("Qh Js 9c").unwrap())));
    let b =
        Isomorphism::from(Observation::from((Hand::try_from("Ah Ks").unwrap(), Hand::try_from("Qc Jd 9h").unwrap())));
    assert_eq!(a, b);
}
