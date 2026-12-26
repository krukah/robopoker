use super::super::myopic::*;
use super::super::*;

#[test]
fn keeps_the_street_alone() {
    assert!(Myopic::recall(40, Gist::river()).0.eq([Edge::Check]));
}

#[test]
fn words_round_trip() {
    let myopic = Myopic::recall(40, Gist::river());
    assert_eq!(Myopic::unpack(myopic.words()), myopic);
}
