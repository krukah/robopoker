use super::*;
use kicker::*;
use monge::*;
use pokerkit::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

// Caches `OT_ε(h, h)`: correct only while the three invariants in README.md
// ("Self-cost cache") hold, else it serves stale values.
const SELF_COST_CACHE_LIMIT: usize = 1 << 18;

thread_local! {
    pub(super) static SELF_COST_CACHE: RefCell<HashMap<u64, Energy>> = RefCell::new(HashMap::new());
    static SCRATCH: RefCell<Scratch> = const { RefCell::new(Scratch::empty()) };
}

/// Entropic optimal transport via Sinkhorn iteration: EMD (Wasserstein-1) between two
/// histograms in O(n²) instead of O(n³ log n), at the price of approximation error.
///
/// Works in the Kantorovich-Rubinstein dual — uniform potentials, alternating LHS/RHS scaling
/// until the potential delta falls under tolerance, then transport cost from the final
/// coupling.
pub struct Sinkhorn<'emd> {
    /// Ground metric for distance between abstractions.
    metric: &'emd Metric,
    /// Source distribution.
    mu: &'emd Histogram,
    /// Target distribution.
    nu: &'emd Histogram,
    /// LHS potential (dual variable).
    lhs: Potential,
    /// RHS potential (dual variable).
    rhs: Potential,
    /// Transport cost cached by `minimize()` to avoid re-scanning potentials in `cost()`.
    cached_cost: Option<Energy>,
}

impl<'emd> Sinkhorn<'emd> {
    fn metric(&self) -> &'emd Metric {
        self.metric
    }

    fn mu(&self) -> &'emd Histogram {
        self.mu
    }

    fn nu(&self) -> &'emd Histogram {
        self.nu
    }

    fn phi(&self) -> &Potential {
        &self.lhs
    }

    fn psi(&self) -> &Potential {
        &self.rhs
    }

    fn phi_mut(&mut self) -> &mut Potential {
        &mut self.lhs
    }

    fn psi_mut(&mut self) -> &mut Potential {
        &mut self.rhs
    }

    fn cached_cost(&self) -> Option<Energy> {
        self.cached_cost
    }

    fn cached_cost_mut(&mut self) -> &mut Option<Energy> {
        &mut self.cached_cost
    }

    /// Runs Sinkhorn iteration until convergence, precomputing the Gibbs kernel
    /// once so scaling reduces to contiguous dot products. Falls back to the
    /// log-domain path if regularization risks `f32` underflow or loses finiteness.
    fn sinkhorn(&mut self) {
        let solved = SCRATCH.with_borrow_mut(|scratch| self.sinkhorn_kernel(scratch));
        if !solved {
            self.sinkhorn_log_domain();
        }
    }

    /// Log-domain Sinkhorn fallback for extreme regularization scales.
    pub(super) fn sinkhorn_log_domain(&mut self) {
        *self.cached_cost_mut() = None;
        *self.phi_mut() = Potential::uniform(self.mu());
        *self.psi_mut() = Potential::uniform(self.nu());
        for _ in 0..Self::iterations() {
            if self.relax() < Self::tolerance() {
                break;
            }
        }
    }

    /// Linear-domain Sinkhorn scaling over the compact support using precomputed `K` and `K^T`.
    fn sinkhorn_kernel(&mut self, scratch: &mut Scratch) -> bool {
        if !scratch.prepare(self.mu(), self.nu(), self.metric(), Self::temperature()) {
            return false;
        }
        if scratch.is_empty() {
            *self.cached_cost_mut() = Some(0.0);
            return true;
        }
        if !scratch.solve(Self::iterations(), Self::tolerance()) {
            return false;
        }
        let cost = scratch.cost();
        if !cost.is_finite() {
            return false;
        }
        scratch.write_lhs(self.phi_mut());
        scratch.write_rhs(self.psi_mut());
        *self.cached_cost_mut() = Some(cost);
        true
    }

    fn relax(&mut self) -> Energy {
        let lhs = self.lhs();
        let lerr = Self::delta(self.phi(), &lhs);
        *self.phi_mut() = lhs;
        let rhs = self.rhs();
        let rerr = Self::delta(self.psi(), &rhs);
        *self.psi_mut() = rhs;
        lerr + rerr
    }

    /// Computes updated LHS potential via Sinkhorn scaling.
    fn lhs(&self) -> Potential {
        let mut next = Potential::zeroes(self.mu());
        self.phi()
            .support()
            .map(|x| (x, self.softmin(x, self.mu(), self.psi())))
            .inspect(|(_, d)| debug_assert!(d.is_finite(), "lhs entropy overflow"))
            .for_each(|(x, d)| next.set(&x, d));
        next
    }

    /// Computes updated RHS potential via Sinkhorn scaling.
    fn rhs(&self) -> Potential {
        let mut next = Potential::zeroes(self.nu());
        self.psi()
            .support()
            .map(|x| (x, self.softmin(x, self.nu(), self.phi())))
            .inspect(|(_, d)| debug_assert!(d.is_finite(), "rhs entropy overflow"))
            .for_each(|(x, d)| next.set(&x, d));
        next
    }

    /// Computes coupling mass at (x, y) from potentials.
    fn coupling(&self, x: Abstraction, y: Abstraction) -> Energy {
        (self.phi().density(&x) + self.psi().density(&y) - self.regularization(x, y)).exp()
    }

    /// Computes log-scale potential update for one support element.
    /// Balances the marginal constraint via softmin over opposing potential.
    fn softmin(&self, x: Abstraction, histogram: &Histogram, potential: &Potential) -> Entropy {
        histogram.density(&x).ln()
            - potential
                .support()
                .map(|y| potential.density(&y) - self.regularization(x, y))
                .map(f32::exp)
                .map(|e| e.max(Energy::MIN_POSITIVE))
                .sum::<Energy>()
                .ln()
    }

    /// Regularized cost: distance / temperature.
    fn regularization(&self, x: Abstraction, y: Abstraction) -> Entropy {
        self.metric().raw_distance(&x, &y) / Self::temperature()
    }

    /// Computes L1 change in potential (stopping criterion).
    fn delta(prev: &Potential, next: &Potential) -> Energy {
        prev.support()
            .map(|x| next.density(&x).exp() - prev.density(&x).exp())
            .map(f32::abs)
            .sum::<Energy>()
    }

    /// Entropic regularization strength. Lower = closer to exact EMD.
    fn temperature() -> Entropy {
        crate::SinkhornHyperParams::DEFAULT.temperature()
    }

    /// Maximum iteration count before forced termination.
    fn iterations() -> usize {
        crate::SinkhornHyperParams::DEFAULT.iterations()
    }

    /// Convergence tolerance for early stopping.
    fn tolerance() -> Energy {
        crate::SinkhornHyperParams::DEFAULT.tolerance()
    }

    /// Sinkhorn divergence: entropic-bias-debiased EMD.
    ///
    /// `S_ε(μ, ν) = OT_ε(μ, ν) − ½·OT_ε(μ, μ) − ½·OT_ε(ν, ν)`
    ///
    /// Restores `S_ε(μ, μ) = 0` and recovers a true semi-metric in the presence of entropic
    /// regularization. The two self-terms cancel the diagonal coupling that the regularizer
    /// cannot reach. See Feydy et al.
    pub fn divergence(mu: &Histogram, nu: &Histogram, metric: &Metric) -> Energy {
        let xy = Sinkhorn::from((mu, nu, metric)).minimize().cost();
        let xx = Self::self_cost(mu, metric);
        let yy = Self::self_cost(nu, metric);
        (xy - 0.5 * xx - 0.5 * yy).max(0.0)
    }

    /// Memoised `OT_ε(h, h)`. Cache key combines histogram content hash
    /// with the metric's street, since two metrics on different streets
    /// over the same histogram shape would yield different self-costs.
    fn self_cost(h: &Histogram, metric: &Metric) -> Energy {
        let ref mut hasher = std::collections::hash_map::DefaultHasher::new();
        h.hash(hasher);
        metric.street().hash(hasher);
        let key = hasher.finish();
        SELF_COST_CACHE.with_borrow_mut(|cache| {
            if let Some(&v) = cache.get(&key) {
                return v;
            }
            let v = Sinkhorn::from((h, h, metric)).minimize().cost();
            if cache.len() >= SELF_COST_CACHE_LIMIT {
                cache.clear();
            }
            cache.insert(key, v);
            v
        })
    }
}

impl Coupling for Sinkhorn<'_> {
    type X = ClusterAbs;
    type Y = ClusterAbs;
    type P = Potential;
    type Q = Potential;
    type M = Metric;

    fn minimize(mut self) -> Self {
        self.sinkhorn();
        self
    }

    fn flow(&self, x: &Self::X, y: &Self::Y) -> Energy {
        self.coupling(**x, **y) * self.metric().raw_distance(x, y)
    }

    fn cost(&self) -> Energy {
        if let Some(cost) = self.cached_cost() {
            debug_assert!(cost.is_finite());
            return cost;
        }
        self.phi()
            .support()
            .flat_map(|x| self.psi().support().map(move |y| (x, y)))
            .map(|(x, y)| self.flow(&ClusterAbs::from(x), &ClusterAbs::from(y)))
            .inspect(|x| debug_assert!(x.is_finite()))
            .sum::<Energy>()
    }
}

impl<'emd> From<(&'emd Histogram, &'emd Histogram, &'emd Metric)> for Sinkhorn<'emd> {
    fn from((mu, nu, metric): (&'emd Histogram, &'emd Histogram, &'emd Metric)) -> Self {
        Self {
            metric,
            mu,
            nu,
            lhs: Potential::uniform(mu),
            rhs: Potential::uniform(nu),
            cached_cost: None,
        }
    }
}
