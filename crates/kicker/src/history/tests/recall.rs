use crate::*;
use deuce::Street;
use pokerkit::Probability;
use std::collections::BTreeMap;
use std::collections::BTreeSet;

/// The board must survive the walk.
#[test]
fn walk_preserves_the_dealt_board() {
    let recall = Witness::initial(Game::root().dealer())
        .push(Action::Call(1))
        .push(Action::Check);
    let flop = recall.head().deck().deal(Street::Pref, &mut rand::rng());
    let recall = recall.push(Action::Draw(flop)).push(Action::Check);
    let after = recall.walk().last().expect("nonempty walk").game();
    assert_eq!(
        after.board_cards().into_iter().collect::<deuce::Hand>(),
        flop,
        "walk must carry the actually-dealt flop, not a re-deal"
    );
    assert!(recall.walk().eq(recall.walk()), "walk consumes no RNG");
}

/// A walk can be entered at any step, and what a bet read as does not depend on what followed it.
#[test]
fn rewinding_keeps_the_steps_before() {
    let recall = Witness::from(Street::Rive);
    (0..=recall.actions().len()).for_each(|steps| {
        let rewound = recall.rewind(steps);
        assert!(rewound.walk().eq(recall.walk().take(steps)));
        assert_eq!(rewound.head(), recall.states().nth(steps).expect("a state"));
    });
}

/// Into a small pot, the grid has several names for the least raise.
#[test]
fn sizes_that_are_one_bet_merge() {
    let limped = Witness::initial(Game::root().dealer())
        .push(Action::Call(1))
        .push(Action::Check);
    let recall = limped.push(Action::Draw(limped.head().deck().deal(Street::Pref, &mut rand::rng())));
    let head = recall.head();
    let least = |edge: &Edge| head.snap(head.actionize(*edge)) == head.raise();
    let policy = recall
        .choices()
        .into_iter()
        .map(|edge| (edge, 1.0))
        .collect::<BTreeMap<_, _>>();
    let merged = recall.merge(policy.clone());
    let names = policy.keys().filter(|edge| least(edge)).count();
    assert!(names > 1);
    assert_eq!(merged.len(), policy.len() - names + 1);
    assert_eq!(recall.menu().into_iter().collect::<BTreeSet<_>>(), merged.keys().copied().collect());
    assert!(
        merged
            .iter()
            .all(|(edge, mass)| *mass == if least(edge) { names as Probability } else { 1.0 })
    );
}
