use crate::*;
use rand::SeedableRng;
use rand::rngs::SmallRng;

struct T;
impl Axis for T {}

impl T {
    fn obs(x: f64) -> Scalar<Self> {
        Scalar::new(x)
    }

    fn lat(xs: impl IntoIterator<Item = f64>) -> Lattice<Self> {
        xs.into_iter().collect()
    }

    fn seeded() -> SmallRng {
        SmallRng::seed_from_u64(0xDEADBEEF)
    }
}

#[test]
fn snap_picks_nearest() {
    let l = T::lat([0.5, 1.0, 2.0]);
    assert_eq!(l.snap(T::obs(0.4)), Anchor::new(0));
    assert_eq!(l.snap(T::obs(0.8)), Anchor::new(1));
    assert_eq!(l.snap(T::obs(3.0)), Anchor::new(2));
}

#[test]
fn harmonic_argmax_deterministic() {
    let l = T::lat([0.5, 1.0]);
    assert_eq!(l.phargmax(T::obs(0.55)), Anchor::new(0));
    assert_eq!(l.phargmax(T::obs(0.95)), Anchor::new(1));
}

#[test]
fn harmonic_clamps_below() {
    let l = T::lat([0.5, 1.0, 2.0]);
    let ref mut rng = T::seeded();
    for _ in 0..50 {
        assert_eq!(l.harmonic(T::obs(0.1), rng), Anchor::new(0));
    }
}

#[test]
fn harmonic_clamps_above() {
    let l = T::lat([0.5, 1.0, 2.0]);
    let ref mut rng = T::seeded();
    for _ in 0..50 {
        assert_eq!(l.harmonic(T::obs(10.0), rng), Anchor::new(2));
    }
}

#[test]
fn harmonic_monte_carlo_matches_formula() {
    let l = T::lat([0.5, 1.0]);
    let ref mut rng = T::seeded();
    let trials = 200_000;
    let lo_hits = (0..trials)
        .filter(|_| l.harmonic(T::obs(0.75), rng) == Anchor::new(0))
        .count();
    let empirical = lo_hits as f64 / f64::from(trials);
    let bracket = l.bracket(T::obs(0.75));
    let expected = l.pharmonic(bracket, T::obs(0.75));
    assert!((empirical - expected).abs() < 0.005, "empirical {empirical} vs expected {expected}");
}

#[test]
fn an_anchor_leads_to_its_payload() {
    let l: Lattice<T, &'static str> = [(0.5, "lo"), (1.0, "mid"), (2.0, "hi")].into_iter().collect();
    let ref mut rng = T::seeded();
    assert_eq!(*l.payload(Snap::anchor(T::obs(0.4), &l, rng)), "lo");
    assert_eq!(*l.payload(Phargmax::anchor(T::obs(1.9), &l, rng)), "hi");
}
