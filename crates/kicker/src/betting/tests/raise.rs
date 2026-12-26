use super::super::*;
use deuce::*;
use pokerkit::*;
use rand::SeedableRng;
use rand::rngs::SmallRng;

impl Raise {
    fn seeded() -> SmallRng {
        SmallRng::seed_from_u64(0xF00DCAFE)
    }
}

/// Opening spot: `translate` with classical+nearest matches the BB-count axis.
/// `B_BLIND` = 2, OPENS = [2, 3, 4, 5]. chips=7 → observed 3.5 BB → ties between 3bb and 4bb; lower wins.
#[test]
fn translate_opening_classical_nearest_ties_low() {
    let ref mut rng = Raise::seeded();
    let out = Raise::new(7, 1000, 0, Street::Pref, 0).translate::<Snap, _, _>((), rng);
    assert_eq!(out, Translated::Snap(Edge::Open(3)));
}

/// Opening spot: below the smallest open clamps to 2bb.
#[test]
fn translate_opening_clamps_low() {
    let ref mut rng = Raise::seeded();
    let out = Raise::new(1, 1000, 0, Street::Pref, 0).translate::<Snap, _, _>((), rng);
    assert_eq!(out, Translated::Snap(Edge::Open(2)));
}

/// Opening spot: above the largest open clamps to 5bb.
#[test]
fn translate_opening_clamps_high() {
    let ref mut rng = Raise::seeded();
    let out = Raise::new(20, 1000, 0, Street::Pref, 0).translate::<Snap, _, _>((), rng);
    assert_eq!(out, Translated::Snap(Edge::Open(5)));
}

/// Post-flop: classical+nearest snaps to the closest pot-fraction anchor.
/// `FLOP_0` = [1/4, 1/2, 1:1, 2:1]. chips=60, pot=100 → 0.6 closer to 1/2 than 1:1 → 1:2.
#[test]
fn translate_postflop_classical_nearest_snaps_to_half() {
    let ref mut rng = Raise::seeded();
    let out = Raise::new(60, 1000, 100, Street::Flop, 0).translate::<Snap, _, _>((), rng);
    assert_eq!(out, Translated::Snap(Edge::Raise(Odds::new(1, 2))));
}

/// `Harmonic` policy converges on the GS formula empirically across many samples.
#[test]
fn translate_harmonic_monte_carlo() {
    let ref mut rng = Raise::seeded();
    let trials = 50_000;
    let mut half_pot_hits = 0;
    for _ in 0..trials {
        match Raise::new(60, 1000, 100, Street::Flop, 0).translate::<Harmonic, _, _>((), rng) {
            Translated::Snap(edge) if edge == Edge::Raise(Odds::new(1, 2)) => half_pot_hits += 1,
            Translated::Snap(edge) if edge == Edge::Raise(Odds::new(1, 1)) => {}
            other => panic!("unexpected: {other:?}"),
        }
    }
    let empirical = f64::from(half_pot_hits) / f64::from(trials);
    let expected = (1.0 - 0.60) * (1.0 + 0.5) / ((1.0 - 0.5) * (1.0 + 0.60));
    assert!((empirical - expected).abs() < 0.01, "empirical {empirical} vs expected {expected}");
}

/// An overbet reads as all-in once all-in is the nearer of the two.
#[test]
fn translate_overbets_toward_all_in() {
    let ref mut rng = Raise::seeded();
    let mut read = |chips| Raise::new(chips, 180, 20, Street::Flop, 1).translate::<Phargmax, _, _>((), rng);
    assert_eq!(read(25), Translated::Snap(Edge::Raise(Odds::new(1, 1))));
    assert_eq!(read(150), Translated::Snap(Edge::Shove));
}

/// A bet the menu made reads back as the edge that made it, though a fraction of a small pot
/// rounds to whole chips.
#[test]
fn a_raise_on_the_menu_reads_as_itself() {
    let ref mut rng = Raise::seeded();
    for street in Street::all() {
        for depth in 0..=MAX_RAISE_REPEATS {
            for pot in 4..=400 {
                for edge in Edge::raises(street, depth) {
                    let raise = Raise::new(edge.into_chips(pot), Chips::MAX, pot, street, depth);
                    assert_eq!(raise.translate::<Snap, _, _>((), rng), Translated::Snap(edge));
                    assert_eq!(raise.translate::<Harmonic, _, _>((), rng), Translated::Snap(edge));
                    assert_eq!(raise.translate::<Phargmax, _, _>((), rng), Translated::Snap(edge));
                    assert_eq!(raise.translate::<Exact, _, _>((), rng), Translated::Snap(edge));
                }
            }
        }
    }
}
