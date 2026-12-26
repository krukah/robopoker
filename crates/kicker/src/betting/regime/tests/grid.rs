use super::super::*;
use crate::*;
use deuce::Street;
use pokerkit::*;

/// `PLURIBUS_INDICES` is the table of truth: every pot-relative cell holds its row's raises.
#[test]
fn edges_are_the_rows_raises() {
    [Street::Pref, Street::Flop, Street::Turn, Street::Rive]
        .into_iter()
        .flat_map(|street| (0..=2).map(move |depth| (street, depth)))
        .zip(PLURIBUS_INDICES)
        .skip(1)
        .for_each(|((street, depth), row)| {
            assert!(
                Pluribus.grid(street, depth).edges().eq(row
                    .iter()
                    .map(|&i| RAISES[i])
                    .map(|(n, d)| Edge::Raise(Odds::new(n, d)))),
                "{street:?}/{depth}"
            );
        });
}

/// The preflop opens are every size in `OPENS`, in order.
#[test]
fn opens_are_the_opening_cell() {
    assert!(
        Pluribus
            .grid(Street::Pref, 0)
            .edges()
            .eq(OPENS.into_iter().map(Edge::Open))
    );
}

/// A fourth raise gets the third's menu, and a fifth gets none.
#[test]
fn deep_raises_reuse_the_last_row() {
    for street in Street::all() {
        assert_eq!(Pluribus.grid(street, 2), Pluribus.grid(street, MAX_RAISE_REPEATS));
        assert_eq!(Pluribus.grid(street, MAX_RAISE_REPEATS + 1).edges().count(), 0);
    }
}
