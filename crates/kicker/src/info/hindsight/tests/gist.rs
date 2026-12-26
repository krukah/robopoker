use super::super::gist::*;
use super::super::*;
use pokerkit::*;

impl Gist {
    /// A river decision's path, nearest first: flop raised, turn checked, river checked once.
    pub(crate) fn river() -> impl Iterator<Item = Edge> {
        [
            Edge::Open(3),
            Edge::Call,
            Edge::Draw,
            Edge::Check,
            Edge::Raise(Odds::new(1, 2)),
            Edge::Call,
            Edge::Draw,
            Edge::Check,
            Edge::Check,
            Edge::Draw,
            Edge::Check,
        ]
        .into_iter()
        .rev()
    }
}

#[test]
fn keeps_every_earlier_street_nearest_first() {
    let gist = Gist::recall(40, Gist::river());
    assert!(gist.subgame().eq([Edge::Check]));
    assert_eq!(gist.byte(0), 6);
    assert_eq!(gist.byte(1), 0);
    assert_eq!(gist.byte(2), (1 | (1 % N + 1) << 2) as u8);
    assert_eq!(gist.byte(3), 1 | 1 << 2);
}

#[test]
fn preflop_has_no_earlier_street() {
    assert_eq!(Gist::recall(0, std::iter::empty()), Gist::default());
}

#[test]
fn words_round_trip() {
    let gist = Gist::recall(40, Gist::river());
    assert_eq!(Gist::unpack(gist.words()), gist);
}
