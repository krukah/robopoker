use crate::state::tests::fixture::*;
use crate::*;

impl Descent<T, E> {
    fn sample() -> Vec<Self> {
        vec![
            Descent(T::Choice, E(0)),
            Descent(T::Choice, E(1)),
            Descent(T::Chance, E(2)),
            Descent(T::Choice, E(3)),
            Descent(T::Choice, E(4)),
        ]
    }
}

#[test]
fn replay_trims_to_current_street() {
    let r = Replay::<G>::new(Descent::sample());
    assert_eq!(r.current_street(), vec![E(3), E(4)]);
}

#[test]
fn replay_with_no_chance_returns_full() {
    let descents = vec![Descent(T::Choice, E(0)), Descent(T::Choice, E(1))];
    let r = Replay::<G>::new(descents);
    assert_eq!(r.current_street(), vec![E(0), E(1)]);
}

#[test]
fn replay_ending_at_chance_has_empty_current() {
    let r = Replay::<G>::new(vec![Descent(T::Choice, E(0)), Descent(T::Chance, E(1))]);
    assert_eq!(r.current_street(), Vec::<E>::new());
}

#[test]
fn prefix_and_story_use_same_trim() {
    let p = Prefix::<G>::new(Descent::sample());
    let t = Story::<G>::new(Descent::sample());
    assert_eq!(p.current_street(), t.current_street());
}

#[test]
fn story_starts_from_prefix() {
    let prefix = Prefix::<G>::new(vec![Descent(T::Choice, E(0))]);
    let mut story = Story::from(&prefix);
    story.push(Descent(T::Choice, E(1)));
    assert_eq!(story.as_slice(), &[Descent(T::Choice, E(0)), Descent(T::Choice, E(1))]);
}

#[test]
fn borrowed_iteration_preserves_order() {
    let r = Replay::<G>::new(Descent::sample());
    let collected: Vec<_> = (&r).into_iter().collect();
    assert_eq!(collected, r.clone().into_inner());
}
