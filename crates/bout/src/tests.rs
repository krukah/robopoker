use super::stats::*;

/// An empty sample reports zeros, never NaN — a benchmark that errored on
/// every hand still has to print a report.
#[test]
fn empty_sample_is_zero() {
    let stats = Stats::of(std::iter::empty());
    assert_eq!(stats.hands(), 0);
    assert_eq!(stats.rate(), 0.0);
    assert_eq!(stats.confidence(), 0.0);
}

/// One observation has a rate but no spread.
#[test]
fn single_sample_has_no_spread() {
    let stats = Stats::of(std::iter::once(-3.0));
    assert!((stats.rate() - -300.0).abs() < f64::EPSILON);
    assert_eq!(stats.stddev(), 0.0);
}

/// Rate is the per-hand mean scaled to 100 hands, and the lower bound
/// sits a confidence half-width below it.
#[test]
fn rate_scales_to_per_hundred() {
    let stats = Stats::of([2.0, -1.0, 2.0, -1.0].into_iter());
    assert!((stats.rate() - 50.0).abs() < 1e-9);
    assert!((stats.lower() - (stats.rate() - stats.confidence())).abs() < f64::EPSILON);
}
