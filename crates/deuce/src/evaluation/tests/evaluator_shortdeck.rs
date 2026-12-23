#![cfg(feature = "shortdeck")]

use super::super::evaluator::*;
use crate::*;

#[test]
fn shortdeck_wheel_straight() {
    let eval = Evaluator::from(Hand::try_from("6s 7h 8d 9c As").unwrap());
    let ranking = eval.find_ranking();
    let kickers = eval.find_kickers(ranking);
    assert_eq!(ranking, Ranking::Straight(Rank::Nine));
    assert_eq!(kickers, Kickers::from(vec![]));
}

#[test]
fn wheel_straight_flush() {
    let eval = Evaluator::from(Hand::try_from("As 6s 7s 8s 9s").unwrap());
    let ranking = eval.find_ranking();
    let kickers = eval.find_kickers(ranking);
    assert_eq!(ranking, Ranking::StraightFlush(Rank::Nine));
    assert_eq!(kickers, Kickers::from(vec![]));
}
