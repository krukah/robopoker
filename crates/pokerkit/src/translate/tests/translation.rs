use super::super::translation::*;
use crate::translate::*;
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
    let ref mut rng = T::seeded();
    assert_eq!(Translation::Snap.resolve(T::obs(0.4), &l, (), rng), Translated::Snap(()));
    assert_eq!(Translation::Snap.resolve(T::obs(0.8), &l, (), rng), Translated::Snap(()));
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
fn resolve_returns_payload() {
    let l: Lattice<T, &'static str> = [(0.5, "lo"), (1.0, "mid"), (2.0, "hi")].into_iter().collect();
    let ref mut rng = T::seeded();
    assert_eq!(Translation::Snap.resolve(T::obs(0.4), &l, 0u32, rng), Translated::Snap("lo"),);
    assert_eq!(Translation::Phargmax.resolve(T::obs(1.9), &l, 0u32, rng), Translated::Snap("hi"),);
}

#[test]
fn exact_snaps_on_anchor_only() {
    let l: Lattice<T, &'static str> = [(0.5, "lo"), (1.0, "mid"), (2.0, "hi")].into_iter().collect();
    let ref mut rng = T::seeded();
    assert_eq!(Translation::Exact.resolve(T::obs(1.0), &l, 42u32, rng), Translated::Snap("mid"));
    assert_eq!(Translation::Exact.resolve(T::obs(0.5), &l, 42u32, rng), Translated::Snap("lo"));
    assert_eq!(Translation::Exact.resolve(T::obs(0.7), &l, 42u32, rng), Translated::Free(42u32));
    assert_eq!(Translation::Exact.resolve(T::obs(5.0), &l, 42u32, rng), Translated::Free(42u32));
}

#[test]
fn exact_snaps_within_relative_tolerance() {
    let l = T::lat([0.5, 1.0, 2.0]);
    // exact hit (plus float noise) on the 1.0 anchor
    assert_eq!(l.exact(T::obs(1.0 / 3.0 + 2.0 / 3.0)), Some(Anchor::new(1)));
    // within the 5% relative band of 1.0 (+4%) → snaps to the anchor
    assert_eq!(l.exact(T::obs(1.04)), Some(Anchor::new(1)));
    // beyond the band of every anchor (20% off 1.0) → off-grid
    assert_eq!(l.exact(T::obs(1.2)), None);
}
