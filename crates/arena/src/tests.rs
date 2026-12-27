use super::*;

/// A series that never moves has nothing left to explain, and no doubt about its mean.
#[test]
fn constant_series_leaves_no_error() {
    let delta = Aivat::summarize(&Metrics::summarize(&[]), vec![2.0; 8]);
    assert_eq!(delta.won(), 16.0);
    assert_eq!(delta.stderr(), 0.0);
    assert_eq!(delta.pvalue(), 1.0);
}

#[test]
fn error_is_the_spread_over_the_root_of_the_hands() {
    let delta = Aivat::summarize(&Metrics::summarize(&[]), vec![3.0, -3.0, 3.0, -3.0]);
    assert_eq!(delta.won(), 0.0);
    assert_eq!(delta.stderr(), 1.5);
}
