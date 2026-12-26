use super::super::line::*;
use super::super::*;
use pokerkit::*;

#[test]
fn passive_street_is_zero() {
    assert_eq!(
        [Edge::Check, Edge::Check]
            .into_iter()
            .fold(Line::default(), Line::push)
            .byte(),
        0
    );
}

#[test]
fn raiser_counts_from_the_street_start() {
    let line = [Edge::Check, Edge::Raise(Odds::new(1, 2)), Edge::Call]
        .into_iter()
        .rev()
        .fold(Line::default(), Line::push);
    assert_eq!(line.raises(), 1);
    assert_eq!(line.raiser(), 1 % N + 1);
}

#[test]
fn raises_cap_at_two() {
    let line = [Edge::Raise(Odds::new(1, 2)), Edge::Raise(Odds::new(1, 1)), Edge::Shove]
        .into_iter()
        .rev()
        .fold(Line::default(), Line::push);
    assert_eq!(line.raises(), 2);
    assert_eq!(line.raiser(), 2 % N + 1);
}
