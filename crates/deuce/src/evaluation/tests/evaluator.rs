#![cfg(not(feature = "shortdeck"))]

use super::super::evaluator::*;
use crate::*;

#[rustfmt::skip]
#[test]
fn high_card() {
    let eval = Evaluator::from(Hand::try_from("As Kh Qd Jc 9s").unwrap());
    let ranking = eval.find_ranking();
    let kickers = eval.find_kickers(ranking);
    assert_eq!(ranking, Ranking::HighCard(Rank::Ace));
    assert_eq!(kickers, Kickers::from(vec![Rank::King, Rank::Queen, Rank::Jack, Rank::Nine]));
}

#[rustfmt::skip]
#[test]
fn one_pair() {
    let eval = Evaluator::from(Hand::try_from("As Ah Kd Qc Js").unwrap());
    let ranking = eval.find_ranking();
    let kickers = eval.find_kickers(ranking);
    assert_eq!(ranking, Ranking::OnePair(Rank::Ace));
    assert_eq!(kickers, Kickers::from(vec![Rank::King, Rank::Queen, Rank::Jack]));
}

#[test]
fn two_pair() {
    let eval = Evaluator::from(Hand::try_from("As Ah Kd Kc Qs").unwrap());
    let ranking = eval.find_ranking();
    let kickers = eval.find_kickers(ranking);
    assert_eq!(ranking, Ranking::TwoPair(Rank::Ace, Rank::King));
    assert_eq!(kickers, Kickers::from(vec![Rank::Queen]));
}

#[test]
fn three_oak() {
    let eval = Evaluator::from(Hand::try_from("As Ah Ad Kc Qs").unwrap());
    let ranking = eval.find_ranking();
    let kickers = eval.find_kickers(ranking);
    assert_eq!(ranking, Ranking::ThreeOAK(Rank::Ace));
    assert_eq!(kickers, Kickers::from(vec![Rank::King, Rank::Queen]));
}

#[test]
fn straight() {
    let eval = Evaluator::from(Hand::try_from("Ts Jh Qd Kc As").unwrap());
    let ranking = eval.find_ranking();
    let kickers = eval.find_kickers(ranking);
    assert_eq!(ranking, Ranking::Straight(Rank::Ace));
    assert_eq!(kickers, Kickers::from(vec![]));
}

#[rustfmt::skip]
#[test]
fn flush() {
    let eval = Evaluator::from(Hand::try_from("As Ks Qs Js 9s").unwrap());
    let ranking = eval.find_ranking();
    let kickers = eval.find_kickers(ranking);
    assert_eq!(ranking, Ranking::Flush(Rank::Ace));
    assert_eq!(kickers, Kickers::from(vec![Rank::King, Rank::Queen, Rank::Jack, Rank::Nine]));
}

#[test]
fn full_house() {
    let eval = Evaluator::from(Hand::try_from("2s 2h 2d 3c 3s").unwrap());
    let ranking = eval.find_ranking();
    let kickers = eval.find_kickers(ranking);
    assert_eq!(ranking, Ranking::FullHouse(Rank::Two, Rank::Three));
    assert_eq!(kickers, Kickers::from(vec![]));
}

#[test]
fn four_oak() {
    let eval = Evaluator::from(Hand::try_from("As Ah Ad Ac Ks").unwrap());
    let ranking = eval.find_ranking();
    let kickers = eval.find_kickers(ranking);
    assert_eq!(ranking, Ranking::FourOAK(Rank::Ace));
    assert_eq!(kickers, Kickers::from(vec![Rank::King]));
}

#[test]
fn straight_flush() {
    let eval = Evaluator::from(Hand::try_from("Ts Js Qs Ks As").unwrap());
    let ranking = eval.find_ranking();
    let kickers = eval.find_kickers(ranking);
    assert_eq!(ranking, Ranking::StraightFlush(Rank::Ace));
    assert_eq!(kickers, Kickers::from(vec![]));
}

#[test]
fn wheel_straight() {
    let eval = Evaluator::from(Hand::try_from("As 2h 3d 4c 5s").unwrap());
    let ranking = eval.find_ranking();
    let kickers = eval.find_kickers(ranking);
    assert_eq!(ranking, Ranking::Straight(Rank::Five));
    assert_eq!(kickers, Kickers::from(vec![]));
}

#[test]
fn wheel_straight_flush() {
    let eval = Evaluator::from(Hand::try_from("As 2s 3s 4s 5s").unwrap());
    let ranking = eval.find_ranking();
    let kickers = eval.find_kickers(ranking);
    assert_eq!(ranking, Ranking::StraightFlush(Rank::Five));
    assert_eq!(kickers, Kickers::from(vec![]));
}

#[test]
fn seven_card_hand() {
    let eval = Evaluator::from(Hand::try_from("As Ah Kd Kc Qs Jh 9d").unwrap());
    let ranking = eval.find_ranking();
    let kickers = eval.find_kickers(ranking);
    assert_eq!(ranking, Ranking::TwoPair(Rank::Ace, Rank::King));
    assert_eq!(kickers, Kickers::from(vec![Rank::Queen]));
}

/// The offsuit ten is the highest card in the hand and takes no part in the
/// flush, so it must not appear among its kickers.
#[rustfmt::skip]
#[test]
fn flush_over_straight() {
    let eval = Evaluator::from(Hand::try_from("4h 6h 7h 8h 9h Ts").unwrap());
    let ranking = eval.find_ranking();
    let kickers = eval.find_kickers(ranking);
    assert_eq!(ranking, Ranking::Flush(Rank::Nine));
    assert_eq!(kickers, Kickers::from(vec![Rank::Eight, Rank::Seven, Rank::Six, Rank::Four]));
}

#[test]
fn full_house_over_flush() {
    let eval = Evaluator::from(Hand::try_from("Kh Ah Ad As Ks Qs Js 9s").unwrap());
    let ranking = eval.find_ranking();
    let kickers = eval.find_kickers(ranking);
    assert_eq!(ranking, Ranking::FullHouse(Rank::Ace, Rank::King));
    assert_eq!(kickers, Kickers::from(vec![]));
}

#[test]
fn four_oak_over_full_house() {
    let eval = Evaluator::from(Hand::try_from("As Ah Ad Ac Ks Kh Qd").unwrap());
    let ranking = eval.find_ranking();
    let kickers = eval.find_kickers(ranking);
    assert_eq!(ranking, Ranking::FourOAK(Rank::Ace));
    assert_eq!(kickers, Kickers::from(vec![Rank::King]));
}

#[test]
fn straight_flush_over_four_oak() {
    let eval = Evaluator::from(Hand::try_from("Ts Js Qs Ks As Ah Ad Ac").unwrap());
    let ranking = eval.find_ranking();
    let kickers = eval.find_kickers(ranking);
    assert_eq!(ranking, Ranking::StraightFlush(Rank::Ace));
    assert_eq!(kickers, Kickers::from(vec![]));
}

#[test]
fn low_straight() {
    let eval = Evaluator::from(Hand::try_from("As 2s 3h 4d 5c 6s").unwrap());
    let ranking = eval.find_ranking();
    let kickers = eval.find_kickers(ranking);
    assert_eq!(ranking, Ranking::Straight(Rank::Six));
    assert_eq!(kickers, Kickers::from(vec![]));
}

#[test]
fn three_pair() {
    let eval = Evaluator::from(Hand::try_from("As Ah Kd Kc Qs Qh Jd").unwrap());
    let ranking = eval.find_ranking();
    let kickers = eval.find_kickers(ranking);
    assert_eq!(ranking, Ranking::TwoPair(Rank::Ace, Rank::King));
    assert_eq!(kickers, Kickers::from(vec![Rank::Queen]));
}

#[test]
fn two_three_oak() {
    let eval = Evaluator::from(Hand::try_from("As Ah Ad Kc Ks Kh Qd").unwrap());
    let ranking = eval.find_ranking();
    let kickers = eval.find_kickers(ranking);
    assert_eq!(ranking, Ranking::FullHouse(Rank::Ace, Rank::King));
    assert_eq!(kickers, Kickers::from(vec![]));
}
