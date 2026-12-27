use super::super::*;
use kicker::Edge;
use subgame::*;

/// A solve offers its picks by number, and every one of them plays some other way on.
#[test]
fn every_pick_is_a_bias_of_its_own() {
    let menu = [Edge::Fold, Edge::Check, Edge::Call, Edge::Open(3), Edge::Shove];
    let tilts = Continuation::all::<{ Bias::COUNT }>()
        .map(Bias::from)
        .map(|bias| menu.map(|edge| bias.tilt(edge) > 1.0))
        .collect::<Vec<_>>();
    assert_eq!(
        tilts,
        [
            [false, false, false, false, false],
            [true, false, false, false, false],
            [false, true, true, false, false],
            [false, false, false, true, true],
        ]
    );
}
