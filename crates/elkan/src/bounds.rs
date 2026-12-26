use crate::Drift;
use crate::Prune;

/// Per-point distance bounds enabling Elkan's triangle-inequality pruning:
/// bounds to all K centroids plus the current assignment (`j` = `c(x)`,
/// `lower` = `l(x, c)`, `error` = `u(x)`).
///
/// Elkan (2003)'s insight: given `d(x, c) ≤ u` and `d(c, c') ≤ 2u`, `d(x, c')`
/// cannot beat `d(x, c)`, so it is never computed.
#[derive(Debug, Clone)]
pub struct Bounds<const K: usize> {
    /// Currently assigned centroid index.
    j: usize,
    /// Lower bounds on distance to each centroid.
    lower: [f32; K],
    /// Upper bound on distance to assigned centroid.
    error: f32,
    /// Whether the upper bound is potentially stale.
    stale: bool,
}

impl<const K: usize> Bounds<K> {
    /// Currently assigned centroid index.
    pub fn j(&self) -> usize {
        self.j
    }

    /// Upper bound on distance to assigned centroid.
    pub fn u(&self) -> f32 {
        self.error
    }

    /// Whether the upper bound may be outdated.
    pub fn stale(&self) -> bool {
        self.stale
    }

    fn lowers(&self) -> &[f32; K] {
        &self.lower
    }

    fn lowers_mut(&mut self) -> &mut [f32; K] {
        &mut self.lower
    }

    fn j_mut(&mut self) -> &mut usize {
        &mut self.j
    }

    fn error_mut(&mut self) -> &mut f32 {
        &mut self.error
    }

    fn stale_mut(&mut self) -> &mut bool {
        &mut self.stale
    }

    /// Gets lower bound for centroid j.
    #[allow(unsafe_code, reason = "unchecked index on the hot path; the bound holds by construction")]
    fn lower(&self, j: usize) -> f32 {
        // SAFETY: j names a centroid, so j < K.
        unsafe { *self.lowers().get_unchecked(j) }
    }

    /// Sets lower bound for centroid j.
    #[allow(unsafe_code, reason = "unchecked index on the hot path; the bound holds by construction")]
    fn set_lower(&mut self, j: usize, value: f32) {
        // SAFETY: j names a centroid, so j < K.
        unsafe { *self.lowers_mut().get_unchecked_mut(j) = value }
    }

    /// Checks if centroid j could be closer than current assignment.
    ///
    /// Returns true (needs checking) if all triangle inequality filters fail:
    /// 1. j ≠ c(x) — not currently assigned
    /// 2. u(x) > l(x,j) — upper bound exceeds lower bound
    /// 3. u(x) > d(c(x),j)/2 — upper bound exceeds half inter-centroid distance
    #[allow(unsafe_code, reason = "unchecked index on the hot path; the bound holds by construction")]
    pub fn has_shifted(&self, pairs: &[[f32; K]; K], j: usize) -> bool {
        // SAFETY: j and the assignment self.j() both name centroids, so both are < K.
        unsafe {
            self.j() != j && self.u() > self.lower(j) && self.u() > 0.5 * pairs.get_unchecked(self.j()).get_unchecked(j)
        }
    }

    /// Checks if this point can skip Step 3 entirely.
    /// True when u(x) ≤ s(c(x)) where s(c) = min_{c'≠c} d(c,c')/2.
    #[allow(unsafe_code, reason = "unchecked index on the hot path; the bound holds by construction")]
    pub fn can_exclude(&self, midpoints: &[f32; K]) -> bool {
        // SAFETY: the assignment self.j() names a centroid, so it is < K.
        unsafe { self.u() <= *midpoints.get_unchecked(self.j()) }
    }

    /// Refreshes upper bound by computing actual distance.
    pub fn refresh(&mut self, distance: f32) {
        self.set_lower(self.j(), distance);
        *self.error_mut() = distance;
        *self.stale_mut() = false;
    }

    /// Records distance to centroid j, reassigning if closer.
    pub fn witness(&mut self, distance: f32, j: usize) {
        self.set_lower(j, distance);
        if distance < self.u() {
            self.assign(distance, j);
        }
    }

    /// Direct assignment (for naive k-means without bound tracking).
    pub fn assign(&mut self, distance: f32, j: usize) {
        *self.j_mut() = j;
        *self.error_mut() = distance;
    }
}

impl<const K: usize> Prune<K> for Bounds<K> {
    fn j(&self) -> usize {
        self.j
    }

    fn settle<F>(&mut self, pairwise: &[[f32; K]; K], midpoints: &[f32; K], distance: F)
    where
        F: Fn(usize) -> f32,
    {
        if self.can_exclude(midpoints) {
            return;
        }
        if self.stale() {
            self.refresh(distance(self.j()));
        }
        (0..K).for_each(|j| {
            if self.has_shifted(pairwise, j) {
                self.witness(distance(j), j);
            }
        });
    }

    /// Elkan's steps 5–6: each lower bound drops by its centroid's movement, the upper bound
    /// grows by the assigned centroid's.
    #[allow(unsafe_code, reason = "unchecked index on the hot path; the bound holds by construction")]
    fn update(&mut self, drift: &Drift<K>) {
        let movements = drift.as_array();
        self.lowers_mut()
            .iter_mut()
            .zip(movements.iter())
            .for_each(|(lower, movement)| *lower = (*lower - movement).max(0.0));
        // SAFETY: the assignment self.j() names a centroid, so it is < K.
        unsafe { *self.error_mut() += *movements.get_unchecked(self.j()) }
        *self.stale_mut() = true;
    }
}

impl<const K: usize> Default for Bounds<K> {
    fn default() -> Self {
        Self {
            j: 0,
            lower: [0.0; K],
            error: 0.0,
            stale: false,
        }
    }
}

impl<const K: usize> From<(usize, f32)> for Bounds<K> {
    fn from((j, upper): (usize, f32)) -> Self {
        Self {
            j,
            lower: [0.0; K],
            error: upper,
            stale: false,
        }
    }
}
