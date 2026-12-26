use super::super::initiative::*;
use super::super::*;

#[test]
fn keeps_pot_and_the_street_before() {
    let Initiative(gist) = Initiative::recall(40, Gist::river());
    assert!(gist.subgame().eq([Edge::Check]));
    assert_eq!(gist.byte(0), 6);
    assert_eq!(gist.byte(1), 0);
    assert_eq!(gist.byte(2), 0);
}
