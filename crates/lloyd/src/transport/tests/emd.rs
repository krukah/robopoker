use super::super::emd::*;
use super::super::*;
use deuce::*;
use monge::*;
use pokerkit::*;

/// equity EMD is symmetric, positive semidefinite, and self-annihilating.

#[test]
fn is_equity_emd_symmetric() {
    let metric = Metric::default();
    let ref h1 = Histogram::from(Observation::from(Street::Turn));
    let ref h2 = Histogram::from(Observation::from(Street::Turn));
    let d12 = metric.emd(h1, h2);
    let d21 = metric.emd(h2, h1);
    assert_eq!(d12, d21);
}

#[test]
fn is_equity_emd_positive() {
    let metric = Metric::default();
    let ref h1 = Histogram::from(Observation::from(Street::Turn));
    let ref h2 = Histogram::from(Observation::from(Street::Turn));
    let d12 = metric.emd(h1, h2);
    let d21 = metric.emd(h2, h1);
    assert!(d12 > 0.);
    assert!(d21 > 0.);
}

#[test]
fn is_equity_emd_zero() {
    let metric = Metric::default();
    let h = Histogram::from(Observation::from(Street::Turn));
    let d = metric.emd(&h, &h);
    assert_eq!(d, 0.);
}

/// sinkhorn EMD is positive semidefinite, approximately symmetric and
/// self-annihilating, and satisfies the triangle inequality.

#[test]
fn is_sinkhorn_emd_triangle() {
    let EMD(metric, h1, h2, h3) = EMD::random();
    let d12 = Sinkhorn::from((&h1, &h2, &metric)).minimize().cost();
    let d23 = Sinkhorn::from((&h2, &h3, &metric)).minimize().cost();
    let d13 = Sinkhorn::from((&h1, &h3, &metric)).minimize().cost();
    assert!(d12 + d23 >= d13, "{d12} + {d23} > {d13}");
    assert!(d12 + d13 >= d23, "{d12} + {d13} > {d23}");
    assert!(d23 + d13 >= d12, "{d23} + {d13} > {d12}");
}

#[test]
fn is_sinkhorn_emd_positive() {
    let EMD(metric, h1, h2, _) = EMD::random();
    let d12 = Sinkhorn::from((&h1, &h2, &metric)).minimize().cost();
    let d21 = Sinkhorn::from((&h2, &h1, &metric)).minimize().cost();
    assert!(d12 > 0., "{d12}");
    assert!(d21 > 0., "{d21}");
}

#[test]
fn is_sinkhorn_emd_zero() {
    const TOLERANCE: f32 = 0.01;
    let EMD(metric, h1, h2, _) = EMD::random();
    let d11 = Sinkhorn::from((&h1, &h1, &metric)).minimize().cost();
    let d22 = Sinkhorn::from((&h2, &h2, &metric)).minimize().cost();
    assert!(d11 <= TOLERANCE, "consider decreasing temp or tolerance\n{d11} {TOLERANCE}");
    assert!(d22 <= TOLERANCE, "consider decreasing temp or tolerance\n{d22} {TOLERANCE}");
}

/// heuristic EMD is positive semidefinite, approximately symmetric, exactly
/// self-annihilating, and satisfies the triangle inequality.

#[test]
fn is_heuristic_emd_triangle() {
    const TOLERANCE: f32 = 1.25;
    let EMD(metric, h1, h2, h3) = EMD::random();
    let d12 = Heuristic::from((&h1, &h2, &metric)).minimize().cost();
    let d23 = Heuristic::from((&h2, &h3, &metric)).minimize().cost();
    let d13 = Heuristic::from((&h1, &h3, &metric)).minimize().cost();
    assert!(d12 + d23 >= d13 / TOLERANCE, "{d12} + {d23} > {d13}");
    assert!(d12 + d13 >= d23 / TOLERANCE, "{d12} + {d13} > {d23}");
    assert!(d23 + d13 >= d12 / TOLERANCE, "{d23} + {d13} > {d12}");
}

#[test]
fn is_heuristic_emd_positive() {
    let EMD(metric, h1, h2, _) = EMD::random();
    let d12 = Heuristic::from((&h1, &h2, &metric)).minimize().cost();
    let d21 = Heuristic::from((&h2, &h1, &metric)).minimize().cost();
    assert!(d12 > 0.);
    assert!(d21 > 0.);
}

#[test]
fn is_heuristic_emd_zero() {
    let EMD(metric, h1, h2, _) = EMD::random();
    let d11 = Heuristic::from((&h1, &h1, &metric)).minimize().cost();
    let d22 = Heuristic::from((&h2, &h2, &metric)).minimize().cost();
    assert_eq!(d11, 0.);
    assert_eq!(d22, 0.);
}
