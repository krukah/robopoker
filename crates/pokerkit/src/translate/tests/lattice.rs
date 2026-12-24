use super::super::lattice::*;
use super::super::*;

struct T;
impl Axis for T {}

impl T {
    fn obs(x: f64) -> Scalar<Self> {
        Scalar::new(x)
    }

    fn lat(xs: impl IntoIterator<Item = f64>) -> Lattice<Self> {
        xs.into_iter().collect()
    }
}

#[test]
fn from_scalars_constructs_unit_payload() {
    let l = T::lat([0.5, 1.0, 2.0]);
    assert_eq!(l.scalars().collect::<Vec<_>>(), vec![0.5, 1.0, 2.0]);
    assert_eq!(l.len(), 3);
}

#[test]
fn from_iter_sorts_unsorted_pairs() {
    let l = [(2.0, "two"), (0.5, "half"), (1.0, "one")]
        .into_iter()
        .collect::<Lattice<T, _>>();
    assert_eq!(l.scalars().collect::<Vec<_>>(), vec![0.5, 1.0, 2.0]);
    assert_eq!(*l.payload(Anchor::new(0)), "half");
    assert_eq!(*l.payload(Anchor::new(2)), "two");
}

#[test]
#[should_panic(expected = "non-empty")]
fn rejects_empty() {
    let _: Lattice<T> = std::iter::empty::<f64>().collect();
}

#[test]
#[should_panic(expected = "finite")]
fn rejects_non_finite() {
    let _: Lattice<T, _> = [(0.0, ()), (f64::NAN, ()), (1.0, ())].into_iter().collect();
}

#[test]
#[should_panic(expected = "ascending")]
fn rejects_duplicate_keys() {
    let _: Lattice<T, _> = [(1.0, 'a'), (1.0, 'b')].into_iter().collect();
}

#[test]
fn bracket_clamps_below_extreme() {
    let l = T::lat([0.5, 1.0, 2.0]);
    let b = l.bracket(T::obs(0.1));
    assert!(b.is_clamped());
    assert_eq!(b.lo(), Anchor::new(0));
    let b = l.bracket(T::obs(0.5));
    assert!(b.is_clamped());
    assert_eq!(b.lo(), Anchor::new(0));
}

#[test]
fn bracket_clamps_above_extreme() {
    let l = T::lat([0.5, 1.0, 2.0]);
    let b = l.bracket(T::obs(2.0));
    assert!(b.is_clamped());
    assert_eq!(b.lo(), Anchor::new(2));
    let b = l.bracket(T::obs(3.0));
    assert!(b.is_clamped());
    assert_eq!(b.lo(), Anchor::new(2));
}

#[test]
fn bracket_inside_returns_distinct_anchors() {
    let l = T::lat([0.5, 1.0, 2.0]);
    let b = l.bracket(T::obs(0.75));
    assert!(!b.is_clamped());
    assert_eq!(b.lo(), Anchor::new(0));
    assert_eq!(b.hi(), Anchor::new(1));
}

#[test]
fn pharmonic_formula_exact() {
    let l = T::lat([0.5, 1.0]);
    let bracket = l.bracket(T::obs(0.75));
    let expected = (1.0 - 0.75) * (1.0 + 0.5) / ((1.0 - 0.5) * (1.0 + 0.75));
    let p = l.pharmonic(bracket, T::obs(0.75));
    assert!((p - expected).abs() < 1e-12);
}
