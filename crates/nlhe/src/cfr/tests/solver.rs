use super::live::Spot;
use crate::*;
use deuce::Observation;
use deuce::Street;
use kicker::*;

impl NlheEncoder<Myopic> {
    /// Heads-up preflop recall from `pov`, having played `actions`.
    fn line(pov: usize, actions: Vec<Action>) -> Witness {
        Witness::from((Turn::Choice(pov), Observation::from(Street::Pref), actions))
    }
}

/// A range is a product over the subject's own decisions, so a seat that made none is uniform.
#[test]
fn only_the_seat_that_acted_has_a_posterior() {
    let opened = NlheEncoder::<Myopic>::line(0, vec![Action::Call(1)]);
    let solver = Flagship::<Myopic>::default();
    assert_eq!(solver.decisions(&opened, NlheTurn::narrator(&opened)), 1);
    assert_eq!(solver.decisions(&opened, NlheTurn::opponent(&opened)), 0);
    let ref facing = opened.with_pov(Turn::Choice(1));
    assert_eq!(solver.decisions(facing, NlheTurn::narrator(facing)), 0);
    assert_eq!(solver.decisions(facing, NlheTurn::opponent(facing)), 1);
}

/// Decision counts belong to the public action history, whichever seat it is seen from.
#[test]
fn decision_counts_are_pov_symmetric() {
    let ref acted = NlheEncoder::<Myopic>::line(0, vec![Action::Call(1), Action::Check]);
    let ref flipped = acted.with_pov(Turn::Choice(1));
    let solver = Flagship::<Myopic>::default();
    assert_eq!(
        solver.decisions(acted, NlheTurn::narrator(acted)),
        solver.decisions(flipped, NlheTurn::opponent(flipped))
    );
    assert_eq!(
        solver.decisions(acted, NlheTurn::opponent(acted)),
        solver.decisions(flipped, NlheTurn::narrator(flipped))
    );
}

/// Nobody has acted, so neither panel is showing anything the blueprint
/// learned — both are the uniform prior over `deck − board`.
#[test]
fn root_node_conditions_on_nothing() {
    let ref root = NlheEncoder::<Myopic>::line(0, vec![]);
    let solver = Flagship::<Myopic>::default();
    assert_eq!(solver.decisions(root, NlheTurn::narrator(root)), 0);
    assert_eq!(solver.decisions(root, NlheTurn::opponent(root)), 0);
}

/// Every hand of the range grid answers the bet that was made, and not the all-in the blueprint took
/// it for.
#[test]
fn the_range_grid_calls_a_bet_told_as_all_in() {
    let facing = Spot::facing(Spot::NUTS, &[Action::Raise(150)]);
    let combos = Runout::blueprint().strategies(&facing);
    assert_eq!(combos.len(), 1128);
    combos.into_iter().map(Combo::into_policy).for_each(|policy| {
        assert!(policy.keys().copied().eq([Edge::Fold, Edge::Call]), "{policy:?}");
        assert!((policy.values().sum::<f32>() - 1.0).abs() < 1e-5);
    });
}
