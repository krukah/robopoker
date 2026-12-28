use super::super::sinkhorn::*;
use super::super::*;
use deuce::Street;
use kicker::*;
use monge::Coupling;

impl Histogram {
    /// Build a Flop histogram from `(abstraction_index, count)` pairs.
    fn flop(entries: &[(usize, usize)]) -> Self {
        let mut h = Self::empty(Street::Flop);
        for &(idx, count) in entries {
            h.set(Abstraction::from((Street::Flop, idx)), count);
        }
        h
    }
}

impl Metric {
    /// Build a deterministic non-trivial Flop ground metric.
    fn flop() -> Self {
        let mut m = Self::new(Street::Flop);
        for i in 0..32 {
            for j in (i + 1)..32 {
                let pair = Pair::new(Street::Flop, i, j);
                let d = (((i * 7 + j * 13) % 97) + 1) as f32 / 100.0;
                m.set(pair, d);
            }
        }
        m
    }
}

impl Sinkhorn<'_> {
    /// Tests share the thread-local cache.
    fn clear() {
        SELF_COST_CACHE.with_borrow_mut(std::collections::HashMap::clear);
    }
}

/// The whole point: `S_ε(μ, μ) = 0`. With the buggy raw OT the diagnostic
/// measured ~0.02 here; this test would fail without the divergence subtraction.
#[test]
fn divergence_is_zero_on_self() {
    Sinkhorn::clear();
    let metric = Metric::flop();
    let h = Histogram::flop(&[(0, 3), (5, 1), (12, 4), (24, 2)]);
    let d = Sinkhorn::divergence(&h, &h, &metric);
    assert!(d.abs() < 1e-4, "expected self-divergence ≈ 0, got {d}");
}

/// `S_ε(μ, ν) = S_ε(ν, μ)`. Cross-Sinkhorn iteration order isn't
/// strictly symmetric numerically, so the assertion uses a small slack.
#[test]
fn divergence_is_symmetric() {
    Sinkhorn::clear();
    let metric = Metric::flop();
    let mu = Histogram::flop(&[(0, 3), (5, 1), (12, 4)]);
    let nu = Histogram::flop(&[(2, 2), (8, 5), (20, 1), (24, 3)]);
    let d12 = Sinkhorn::divergence(&mu, &nu, &metric);
    let d21 = Sinkhorn::divergence(&nu, &mu, &metric);
    assert!((d12 - d21).abs() < 1e-3, "asymmetric: {d12} vs {d21}");
}

/// First call populates two cache entries (one per unique input); second call hits both and
/// the cache size stays put. This is the observable contract of the cache.
#[test]
fn cache_populates_one_entry_per_unique_input() {
    Sinkhorn::clear();
    let metric = Metric::flop();
    let mu = Histogram::flop(&[(0, 3), (5, 1)]);
    let nu = Histogram::flop(&[(2, 2), (8, 5)]);
    let _ = Sinkhorn::divergence(&mu, &nu, &metric);
    let after_first = SELF_COST_CACHE.with_borrow(std::collections::HashMap::len);
    assert_eq!(after_first, 2, "expected 2 self-cost entries");
    let _ = Sinkhorn::divergence(&mu, &nu, &metric);
    let after_second = SELF_COST_CACHE.with_borrow(std::collections::HashMap::len);
    assert_eq!(after_second, 2, "cache should not grow on repeat");
}

/// Three unique histograms used across two calls → three distinct cache keys. Confirms the
/// hash collapses repeats but separates distinct content.
#[test]
fn cache_separates_distinct_histograms() {
    Sinkhorn::clear();
    let metric = Metric::flop();
    let h0 = Histogram::flop(&[(0, 1)]);
    let h1 = Histogram::flop(&[(1, 1)]);
    let h2 = Histogram::flop(&[(2, 1)]);
    let _ = Sinkhorn::divergence(&h0, &h1, &metric);
    let _ = Sinkhorn::divergence(&h1, &h2, &metric);
    let size = SELF_COST_CACHE.with_borrow(std::collections::HashMap::len);
    assert_eq!(size, 3, "expected 3 unique self-cost entries");
}

/// Cached value must equal the value computed without the cache, for the same inputs. Bug
/// fence: a hash collision producing wrong values would surface here.
#[test]
fn cache_returns_same_value_as_fresh_computation() {
    Sinkhorn::clear();
    let metric = Metric::flop();
    let mu = Histogram::flop(&[(0, 3), (5, 1), (12, 4)]);
    let nu = Histogram::flop(&[(2, 2), (8, 5), (24, 3)]);
    let warm = Sinkhorn::divergence(&mu, &nu, &metric);
    Sinkhorn::clear();
    let cold = Sinkhorn::divergence(&mu, &nu, &metric);
    assert!((warm - cold).abs() < 1e-6, "warm={warm} cold={cold}");
}

/// Fast kernel scaling matches the log-domain fallback on both total cost and per-pair flows.
#[test]
fn kernel_matches_log_domain_reference() {
    let metric = Metric::flop();
    let mu = Histogram::flop(&[(0, 3), (5, 1), (12, 4), (19, 2), (24, 5)]);
    let nu = Histogram::flop(&[(2, 2), (8, 5), (12, 1), (20, 3), (27, 4)]);
    let fast = Sinkhorn::from((&mu, &nu, &metric)).minimize();
    let mut reference = Sinkhorn::from((&mu, &nu, &metric));
    reference.sinkhorn_log_domain();
    assert!(
        (fast.cost() - reference.cost()).abs() < 1e-5,
        "cost mismatch: fast={} ref={}",
        fast.cost(),
        reference.cost()
    );
    let mut flow_sum = 0.0f32;
    for x in mu.support() {
        for y in nu.support() {
            let fx = ClusterAbs::from(x);
            let fy = ClusterAbs::from(y);
            let ff = fast.flow(&fx, &fy);
            let rf = reference.flow(&fx, &fy);
            assert!((ff - rf).abs() < 1e-5, "flow mismatch at ({x:?},{y:?}): {ff} vs {rf}");
            flow_sum += ff;
        }
    }
    assert!((fast.cost() - flow_sum).abs() < 1e-5, "cached cost {} != flow sum {}", fast.cost(), flow_sum);
}

/// Reusing the fixed-size thread-local scratch across shrinking support sizes never leaks stale tail entries.
#[test]
fn scratch_reuse_across_varying_support_sizes() {
    let metric = Metric::flop();
    let large_mu = Histogram::flop(&[
        (0, 1),
        (2, 2),
        (5, 3),
        (8, 4),
        (11, 2),
        (14, 1),
        (17, 5),
        (21, 2),
        (25, 3),
    ]);
    let large_nu = Histogram::flop(&[(1, 3), (4, 1), (7, 4), (10, 2), (15, 5), (19, 1), (26, 2)]);
    let large_fast = Sinkhorn::from((&large_mu, &large_nu, &metric)).minimize();
    let mut large_ref = Sinkhorn::from((&large_mu, &large_nu, &metric));
    large_ref.sinkhorn_log_domain();
    assert!(
        (large_fast.cost() - large_ref.cost()).abs() < 1e-5,
        "large mismatch: fast={} ref={}",
        large_fast.cost(),
        large_ref.cost()
    );
    let small_mu = Histogram::flop(&[(0, 2), (9, 3)]);
    let small_nu = Histogram::flop(&[(3, 1), (12, 4), (22, 2)]);
    let small_fast = Sinkhorn::from((&small_mu, &small_nu, &metric)).minimize();
    let mut small_ref = Sinkhorn::from((&small_mu, &small_nu, &metric));
    small_ref.sinkhorn_log_domain();
    assert!(
        (small_fast.cost() - small_ref.cost()).abs() < 1e-5,
        "small mismatch: fast={} ref={}",
        small_fast.cost(),
        small_ref.cost()
    );
}

/// Unnormalized large distances trigger the log-domain fallback cleanly without NaN/Inf.
#[test]
fn high_cost_metric_falls_back_cleanly() {
    let mut metric = Metric::new(Street::Flop);
    metric.set(Pair::new(Street::Flop, 0, 1), 3.0);
    let mu = Histogram::flop(&[(0, 2), (1, 1)]);
    let nu = Histogram::flop(&[(0, 1), (1, 2)]);
    let cost = Sinkhorn::from((&mu, &nu, &metric)).minimize().cost();
    assert!(cost.is_finite() && cost > 0.0, "expected finite positive cost, got {cost}");
}
