use super::super::census::*;
use deuce::Street;
use kicker::*;

#[test]
fn positions_are_the_same_every_run() {
    let census = Census::from((Abstraction::from((Street::Flop, 7)), 10_000, 0.01, 0.5, 0.1));
    assert_eq!(census.positions(32), census.positions(32));
}

#[test]
fn positions_differ_between_buckets() {
    let one = Census::from((Abstraction::from((Street::Flop, 7)), 10_000, 0.01, 0.5, 0.1));
    let two = Census::from((Abstraction::from((Street::Flop, 8)), 10_000, 0.01, 0.5, 0.1));
    assert_ne!(one.positions(32), two.positions(32));
}

#[test]
fn a_small_bucket_is_sampled_whole() {
    let census = Census::from((Abstraction::from((Street::Flop, 7)), 12, 0.01, 0.5, 0.1));
    assert_eq!((0..12).collect::<Vec<i32>>(), census.positions(128));
}
