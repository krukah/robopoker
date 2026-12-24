use super::super::*;
use kicker::*;
use pokerkit::Probability;
use rand::SeedableRng;

impl Policy {
    fn lopsided() -> Self {
        [(Edge::Fold, 1.0), (Edge::Check, 3.0)].into_iter().collect()
    }

    fn rng(seed: u64) -> rand::rngs::SmallRng {
        rand::rngs::SmallRng::seed_from_u64(seed)
    }
}

#[test]
fn weights_normalize_on_read() {
    assert_eq!(Policy::lopsided().mass(Edge::Fold), 0.25);
    assert_eq!(Policy::lopsided().mass(Edge::Check), 0.75);
    assert_eq!(Policy::lopsided().mass(Edge::Shove), 0.0);
}

#[test]
fn an_unreached_information_set_is_empty() {
    assert!(Policy::default().is_empty());
    assert_eq!(Policy::default().favorite(), None);
    assert_eq!(Policy::default().draw(&mut Policy::rng(0)), None);
}

/// Drawing has to track the weights, not the argmax — a rollout that always
/// plays the favorite is measuring a bot nobody deployed.
#[test]
fn drawing_tracks_the_weights() {
    let ref mut rng = Policy::rng(42);
    let folds = (0..4000)
        .filter_map(|_| Policy::lopsided().draw(rng))
        .filter(|e| *e == Edge::Fold)
        .count();
    assert_eq!(Policy::lopsided().favorite(), Some(Edge::Check));
    assert!((900..1100).contains(&folds), "drew Fold {folds} times in 4000, want ~1000");
}

#[test]
fn unsound_weights_are_ignored() {
    let policy = [(Edge::Fold, Probability::NAN), (Edge::Check, -1.0), (Edge::Shove, 2.0)]
        .into_iter()
        .collect::<Policy>();
    assert_eq!(policy.total(), 2.0);
    assert_eq!(policy.mass(Edge::Shove), 1.0);
    assert_eq!(policy.favorite(), Some(Edge::Shove));
    assert_eq!(policy.draw(&mut Policy::rng(0)), Some(Edge::Shove));
}
