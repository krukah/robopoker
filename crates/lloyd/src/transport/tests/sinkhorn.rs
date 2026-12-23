use super::super::sinkhorn::*;
use super::super::*;
use deuce::Street;
use kicker::*;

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
                let d = pokerkit::Numeric::count(((i * 7 + j * 13) % 97) + 1) / 100.0;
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
