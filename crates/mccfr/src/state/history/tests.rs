use crate::state::tests::fixture::*;
use crate::*;

#[test]
fn trace_pairs_each_edge_with_its_turn() {
    let replay = Replay::<G>::trace([E(0), E(1), E(2), E(3)]);
    assert_eq!(
        replay.as_slice(),
        &[
            Descent(T::Choice, E(0)),
            Descent(T::Choice, E(1)),
            Descent(T::Chance, E(2)),
            Descent(T::Choice, E(3))
        ]
    );
    assert_eq!(replay.current_street(), vec![E(3)]);
}
