use super::*;
use deuce::*;
use kicker::*;
use pokerkit::*;

/// Maximum support size on any street, fixed at compile time so scratch
/// buffers never allocate and live in thread-local static storage.
const K: usize = KMEANS_MAX_CLUSTER_COUNT;
const _: () = assert!(N_PREF <= K);
const _: () = assert!(N_FLOP <= K);
const _: () = assert!(N_TURN <= K);
const _: () = assert!(N_RIVE <= K);

// Threshold on max(C[i, j] / T) below which exp(-C[i, j] / T) stays safely above
// f32::MIN_POSITIVE (~1.175e-38, exp(-87.3)) so linear-domain scaling avoids underflow.
const KERNEL_DOMAIN_MAX_REG: Entropy = 75.0;

/// Reusable fixed-size workspace for linear-domain Sinkhorn scaling.
///
/// Sized at [`KMEANS_MAX_CLUSTER_COUNT`] (~800 KB) so every bound is known at
/// compile time; initialize in `thread_local!` via `const { }` so it never lands
/// on the stack.
pub(super) struct Scratch {
    m: usize,
    n: usize,
    xs: [Abstraction; K],
    ys: [Abstraction; K],
    mu: [Energy; K],
    nu: [Energy; K],
    u: [Energy; K],
    v: [Energy; K],
    costs: [Energy; K * K],
    k_row: [Energy; K * K],
    k_col: [Energy; K * K],
}

impl Scratch {
    /// Zeroed scratch space for compile-time `thread_local!` initialization.
    #[allow(
        clippy::large_stack_arrays,
        reason = "const-evaluated into thread_local! static storage, never on the stack"
    )]
    pub(super) const fn empty() -> Self {
        Self {
            m: 0,
            n: 0,
            xs: [Abstraction::new(Street::Pref, 0); K],
            ys: [Abstraction::new(Street::Pref, 0); K],
            mu: [0.0; K],
            nu: [0.0; K],
            u: [0.0; K],
            v: [0.0; K],
            costs: [0.0; K * K],
            k_row: [0.0; K * K],
            k_col: [0.0; K * K],
        }
    }

    /// Whether either loaded support is empty.
    pub(super) fn is_empty(&self) -> bool {
        self.m() == 0 || self.n() == 0
    }

    /// Extracts compact supports and precomputes ground costs, `K`, and `K^T`.
    /// Returns `false` if `max(C / T)` risks `f32` underflow in the Gibbs kernel.
    pub(super) fn prepare(&mut self, mu: &Histogram, nu: &Histogram, metric: &Metric, temperature: Entropy) -> bool {
        self.load_supports(mu, nu);
        if self.is_empty() {
            return true;
        }
        let inv_temp = 1.0 / temperature;
        let max_reg = self.fill_costs(metric, inv_temp);
        if !max_reg.is_finite() || max_reg > KERNEL_DOMAIN_MAX_REG {
            return false;
        }
        self.fill_kernel(inv_temp);
        true
    }

    /// Runs linear-domain Sinkhorn scaling until convergence or iteration cap.
    /// Returns `false` if scaling factors lose finiteness or positivity.
    pub(super) fn solve(&mut self, iterations: usize, tolerance: Energy) -> bool {
        self.init_scaling();
        for _ in 0..iterations {
            let err = self.relax();
            if !err.is_finite() {
                return false;
            }
            if err < tolerance {
                break;
            }
        }
        self.is_valid()
    }

    /// Writes the converged LHS log-potential back into `phi`.
    pub(super) fn write_lhs(&self, phi: &mut Potential) {
        Self::write_potential(phi, &self.xs()[..self.m()], &self.u()[..self.m()]);
    }

    /// Writes the converged RHS log-potential back into `psi`.
    pub(super) fn write_rhs(&self, psi: &mut Potential) {
        Self::write_potential(psi, &self.ys()[..self.n()], &self.v()[..self.n()]);
    }

    /// Computes transport cost from the converged scaling vectors and kernel.
    pub(super) fn cost(&self) -> Energy {
        let (m, n) = (self.m(), self.n());
        let v = &self.v()[..n];
        let mut total = 0.0;
        for (i, &ui) in self.u()[..m].iter().enumerate() {
            let row_off = i * n;
            let k_r = &self.k_row()[row_off..row_off + n];
            let c_r = &self.costs()[row_off..row_off + n];
            let mut row_sum = 0.0;
            for ((&k, &c), &vj) in k_r.iter().zip(c_r).zip(v) {
                row_sum += vj * k * c;
            }
            total += ui * row_sum;
        }
        total
    }

    fn load_supports(&mut self, mu: &Histogram, nu: &Histogram) {
        let (xs, weights) = self.lhs_support_mut();
        let m = Self::collect_support(mu, xs, weights);
        *self.m_mut() = m;
        let (ys, weights) = self.rhs_support_mut();
        let n = Self::collect_support(nu, ys, weights);
        *self.n_mut() = n;
    }

    fn collect_support(hist: &Histogram, abs: &mut [Abstraction; K], weights: &mut [Energy; K]) -> usize {
        let mut len = 0;
        for x in hist.support() {
            abs[len] = x;
            weights[len] = hist.density(&x);
            len += 1;
        }
        len
    }

    fn fill_costs(&mut self, metric: &Metric, inv_temp: Entropy) -> Entropy {
        let (m, n) = (self.m(), self.n());
        let (xs, ys, costs) = self.cost_parts();
        let mut max_reg = 0.0;
        for (i, x) in xs[..m].iter().enumerate() {
            let row = &mut costs[i * n..(i + 1) * n];
            for (c, y) in row.iter_mut().zip(&ys[..n]) {
                let d = metric.raw_distance(x, y);
                let reg = d * inv_temp;
                if reg > max_reg || !reg.is_finite() {
                    max_reg = reg;
                }
                *c = d;
            }
        }
        max_reg
    }

    fn fill_kernel(&mut self, inv_temp: Entropy) {
        let (m, n) = (self.m(), self.n());
        let (costs, k_row, k_col) = self.kernel_parts();
        for i in 0..m {
            let row_off = i * n;
            let c_row = &costs[row_off..row_off + n];
            let k_r = &mut k_row[row_off..row_off + n];
            for j in 0..n {
                let k = (-c_row[j] * inv_temp).exp();
                k_r[j] = k;
                k_col[j * m + i] = k;
            }
        }
    }

    fn init_scaling(&mut self) {
        let (m, n) = (self.m(), self.n());
        self.u_mut()[..m].fill(1.0 / m as Energy);
        self.v_mut()[..n].fill(1.0 / n as Energy);
    }

    fn relax(&mut self) -> Energy {
        self.lhs() + self.rhs()
    }

    fn lhs(&mut self) -> Energy {
        let (m, n) = (self.m(), self.n());
        let (k_row, mu, v, u) = self.lhs_parts();
        Self::scale(k_row, &mu[..m], &v[..n], &mut u[..m])
    }

    fn rhs(&mut self) -> Energy {
        let (m, n) = (self.m(), self.n());
        let (k_col, nu, u, v) = self.rhs_parts();
        Self::scale(k_col, &nu[..n], &u[..m], &mut v[..n])
    }

    fn scale(kernel: &[Energy], weights: &[Energy], other: &[Energy], target: &mut [Energy]) -> Energy {
        let cols = other.len();
        let mut err = 0.0;
        for ((row, slot), &w) in kernel.chunks_exact(cols).zip(target.iter_mut()).zip(weights) {
            let denom = Self::dot4(row, other).max(Energy::MIN_POSITIVE);
            let next = w / denom;
            err += (next - *slot).abs();
            *slot = next;
        }
        err
    }

    /// Four-way independent accumulator dot product over contiguous slices.
    #[inline]
    fn dot4(a: &[Energy], b: &[Energy]) -> Energy {
        let mut a0 = 0.0;
        let mut a1 = 0.0;
        let mut a2 = 0.0;
        let mut a3 = 0.0;
        let (chunks_a, rem_a) = a.as_chunks::<4>();
        let (chunks_b, rem_b) = b.as_chunks::<4>();
        for (ca, cb) in chunks_a.iter().zip(chunks_b.iter()) {
            a0 += ca[0] * cb[0];
            a1 += ca[1] * cb[1];
            a2 += ca[2] * cb[2];
            a3 += ca[3] * cb[3];
        }
        let mut sum = (a0 + a1) + (a2 + a3);
        for (&x, &y) in rem_a.iter().zip(rem_b.iter()) {
            sum += x * y;
        }
        sum
    }

    fn is_valid(&self) -> bool {
        self.u()[..self.m()]
            .iter()
            .chain(&self.v()[..self.n()])
            .all(|&x| x > 0.0 && x.is_finite())
    }

    fn write_potential(potential: &mut Potential, support: &[Abstraction], scaling: &[Energy]) {
        for (x, &s) in support.iter().zip(scaling) {
            potential.set(x, s.ln());
        }
    }

    fn lhs_support_mut(&mut self) -> (&mut [Abstraction; K], &mut [Energy; K]) {
        let Self { xs, mu, .. } = self;
        (xs, mu)
    }

    fn rhs_support_mut(&mut self) -> (&mut [Abstraction; K], &mut [Energy; K]) {
        let Self { ys, nu, .. } = self;
        (ys, nu)
    }

    fn cost_parts(&mut self) -> (&[Abstraction; K], &[Abstraction; K], &mut [Energy; K * K]) {
        let Self { xs, ys, costs, .. } = self;
        (xs, ys, costs)
    }

    fn kernel_parts(&mut self) -> (&[Energy; K * K], &mut [Energy; K * K], &mut [Energy; K * K]) {
        let Self {
            costs, k_row, k_col, ..
        } = self;
        (costs, k_row, k_col)
    }

    fn lhs_parts(&mut self) -> (&[Energy; K * K], &[Energy; K], &[Energy; K], &mut [Energy; K]) {
        let Self { k_row, mu, v, u, .. } = self;
        (k_row, mu, v, u)
    }

    fn rhs_parts(&mut self) -> (&[Energy; K * K], &[Energy; K], &[Energy; K], &mut [Energy; K]) {
        let Self { k_col, nu, u, v, .. } = self;
        (k_col, nu, u, v)
    }

    fn m(&self) -> usize {
        self.m
    }

    fn n(&self) -> usize {
        self.n
    }

    fn m_mut(&mut self) -> &mut usize {
        &mut self.m
    }

    fn n_mut(&mut self) -> &mut usize {
        &mut self.n
    }

    fn xs(&self) -> &[Abstraction; K] {
        &self.xs
    }

    fn ys(&self) -> &[Abstraction; K] {
        &self.ys
    }

    fn u(&self) -> &[Energy; K] {
        &self.u
    }

    fn v(&self) -> &[Energy; K] {
        &self.v
    }

    fn u_mut(&mut self) -> &mut [Energy; K] {
        &mut self.u
    }

    fn v_mut(&mut self) -> &mut [Energy; K] {
        &mut self.v
    }

    fn costs(&self) -> &[Energy; K * K] {
        &self.costs
    }

    fn k_row(&self) -> &[Energy; K * K] {
        &self.k_row
    }
}
