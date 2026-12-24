use super::*;
use monge::*;
use pokerkit::*;
use std::collections::BTreeMap;

/// Test fixture for EMD property verification.
pub struct EMD(pub(super) Metric, pub(super) Histogram, pub(super) Histogram, pub(super) Histogram);

impl EMD {
    /// Returns the random metric.
    pub fn metric(&self) -> &Metric {
        &self.0
    }

    /// Computes EMD via Sinkhorn between first two histograms.
    pub fn sinkhorn(&self) -> Sinkhorn<'_> {
        Sinkhorn::from((&self.1, &self.2, &self.0)).minimize()
    }

    /// Computes EMD via greedy heuristic between first two histograms.
    pub fn heuristic(&self) -> Heuristic<'_> {
        Heuristic::from((&self.1, &self.2, &self.0)).minimize()
    }

    /// Destructures into components.
    pub fn inner(self) -> (Metric, Histogram, Histogram, Histogram) {
        (self.0, self.1, self.2, self.3)
    }
}

impl Arbitrary for EMD {
    fn random() -> Self {
        // construct random metric satisfying symmetric semipositivity
        let p = Histogram::random();
        let q = Histogram::random();
        let r = Histogram::random();
        let m = Metric::from(
            std::iter::empty()
                .chain(p.support())
                .chain(q.support())
                .chain(r.support())
                .flat_map(|x| {
                    std::iter::empty()
                        .chain(p.support())
                        .chain(q.support())
                        .chain(r.support())
                        .map(move |y| (x, y))
                })
                .filter(|(x, y)| x > y)
                .map(|(x, y)| Pair::from((&x, &y)))
                .map(|paired| (paired, rand::random::<f32>()))
                .collect::<BTreeMap<_, _>>(),
        );
        Self(m, p, q, r)
    }
}
