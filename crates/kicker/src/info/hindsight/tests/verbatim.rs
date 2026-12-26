use super::super::verbatim::*;
use super::super::*;
use pokerkit::*;

#[test]
fn keeps_every_earlier_edge() {
    let verbatim = Verbatim::recall(40, Gist::river());
    assert!(verbatim.subgame().eq([Edge::Check]));
    assert!(
        verbatim
            .earlier()
            .to_owned()
            .eq(Gist::river().skip(2).collect::<Path<HINDSIGHT_WORDS>>().rev())
    );
}

/// `recall` keeps only the nearest edges rather than panicking, so a grid hand that
/// overflowed would collide silently in training.
#[test]
fn fits_every_grid_hand() {
    (0..1 << 10)
        .map(|_| Witness::from(deuce::Street::Rive))
        .for_each(|w| assert!(w.history().len() <= Path::<HINDSIGHT_WORDS>::CAPACITY));
}

#[test]
fn words_round_trip() {
    let verbatim = Verbatim::recall(40, Gist::river());
    assert_eq!(Verbatim::unpack(verbatim.words()), verbatim);
}
