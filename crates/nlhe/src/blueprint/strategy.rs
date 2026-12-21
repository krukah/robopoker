use super::*;
use kicker::*;
use mccfr::*;
use monge::*;
use pokerkit::*;
use std::collections::BTreeMap;

/// A trained strategy for one information set — the query output format for blueprint
/// strategies.
///
/// The accumulated mass per action is *not* a distribution; go through
/// [`policy()`](Self::policy), which normalizes and floors at `POLICY_MIN` so no action ends up
/// at zero probability. The [`Density`] impl normalizes the same way.
#[derive(Debug, Clone, PartialEq)]
pub struct Strategy {
    info: NlheInfo,
    accumulated: BTreeMap<Edge, Probability>,
    visits: BTreeMap<Edge, u32>,
    payoff: f32,
}

impl Strategy {
    /// The information set this strategy applies to.
    #[must_use]
    pub fn info(&self) -> &NlheInfo {
        &self.info
    }
    /// Raw accumulated probability mass per action.
    #[must_use]
    pub fn accumulated(&self) -> &BTreeMap<Edge, Probability> {
        &self.accumulated
    }
    /// Encounter visits per action.
    #[must_use]
    pub fn visits(&self) -> &BTreeMap<Edge, u32> {
        &self.visits
    }
    /// Expected value of this information set, stored as an incremental mean.
    #[must_use]
    pub fn payoff(&self) -> f32 {
        self.payoff
    }
    /// Normalized action probabilities, floored so no weight is zero.
    #[must_use]
    pub fn policy(&self) -> BTreeMap<Edge, Probability> {
        let denom = self
            .accumulated()
            .values()
            .map(|&p| p.max(EPSILON))
            .sum::<Probability>();
        self.accumulated()
            .iter()
            .map(|(&edge, &policy)| (edge, policy.max(EPSILON) / denom))
            .collect()
    }
    /// Dirac-sharpened copy: all mass onto the highest-mass edge. Pure
    /// post-processing — visits and payoff describe the underlying training
    /// and stay untouched.
    #[must_use]
    pub fn argmax(&self) -> Self {
        Self {
            info: *self.info(),
            accumulated: Strategy::argmax_of(self.accumulated()),
            visits: self.visits().clone(),
            payoff: self.payoff(),
        }
    }
}

impl Density for Strategy {
    type Support = NlheEdge;

    fn density(&self, edge: &Self::Support) -> Probability {
        let denom = self
            .accumulated()
            .values()
            .map(|&p| p.max(EPSILON))
            .sum::<Probability>();
        self.accumulated()
            .get(edge.as_ref())
            .map_or(0., |&p| p.max(EPSILON) / denom)
    }

    fn support(&self) -> impl Iterator<Item = Self::Support> {
        self.accumulated().keys().copied().map(NlheEdge::from)
    }
}

impl From<(NlheInfo, Vec<Decision<NlheEdge>>)> for Strategy {
    fn from((info, decisions): (NlheInfo, Vec<Decision<NlheEdge>>)) -> Self {
        let payoff = decisions.first().map_or(0.0, mccfr::Decision::payoff);
        let accumulated = info
            .choices()
            .into_iter()
            .map(|edge| {
                (
                    edge,
                    decisions
                        .iter()
                        .find(|d| Edge::from(*d.edge()) == edge)
                        .map(mccfr::Decision::mass)
                        .expect("empty decision tree"),
                )
            })
            .collect::<BTreeMap<_, _>>();
        let visits = info
            .choices()
            .into_iter()
            .map(|edge| {
                (
                    edge,
                    decisions
                        .iter()
                        .find(|d| Edge::from(*d.edge()) == edge)
                        .map(mccfr::Decision::visits)
                        .expect("empty decision tree"),
                )
            })
            .collect::<BTreeMap<_, _>>();
        Self {
            info,
            accumulated,
            visits,
            payoff,
        }
    }
}

impl From<ApiStrategy> for Strategy {
    fn from(
        ApiStrategy {
            history,
            present,
            choices,
            field,
            accumulated,
            visits,
            payoff,
            ..
        }: ApiStrategy,
    ) -> Self {
        Self {
            info: NlheInfo::from((history, present, choices, field)),
            accumulated,
            visits,
            payoff,
        }
    }
}

impl Strategy {
    /// Collapses a probability distribution to a Dirac delta on its mode:
    /// the max-mass key gets 1.0, all others 0.0. Ties broken by
    /// `BTreeMap` ordering. Reused by [`Strategy::argmax`] and the
    /// `Dirac` brain in `parlor` so they share semantics.
    #[must_use]
    pub fn argmax_of<K>(probs: &BTreeMap<K, Probability>) -> BTreeMap<K, Probability>
    where
        K: Ord + Copy,
    {
        let mode = probs
            .iter()
            .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
            .map(|(k, _)| *k);
        probs
            .keys()
            .map(|k| (*k, if Some(*k) == mode { 1.0 } else { 0.0 }))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pokerkit::Arbitrary;

    impl Strategy {
        fn build(data: &[(Action, Probability)]) -> Self {
            Self {
                info: NlheInfo::random(),
                accumulated: data.iter().map(|(a, p)| (Edge::from(*a), *p)).collect(),
                visits: data.iter().map(|(a, _)| (Edge::from(*a), 0u32)).collect(),
                payoff: 0.0,
            }
        }

        fn sums(&self) -> Probability {
            self.policy().values().sum()
        }

        fn close(a: Probability, b: Probability) -> bool {
            (a - b).abs() < 1e-6
        }
    }

    #[test]
    fn unitarity() {
        let s = Strategy::build(&[(Action::Fold, 10.0), (Action::Check, 20.0), (Action::Call(10), 30.0)]);
        assert!(Strategy::close(s.sums(), 1.0));
    }

    #[test]
    fn epsilons() {
        let s = Strategy::build(&[(Action::Fold, 0.0), (Action::Check, 0.0), (Action::Call(10), 100.0)]);
        let p = s.policy();
        assert!(Strategy::close(s.sums(), 1.0));
        assert!(p[&Edge::from(Action::Call(10))] > 0.99);
    }

    #[test]
    fn clamping() {
        let s = Strategy::build(&[(Action::Fold, 0.0), (Action::Check, 0.0)]);
        let p = s.policy();
        assert!(Strategy::close(s.sums(), 1.0));
        assert!(Strategy::close(p[&Edge::from(Action::Fold)], 0.5));
        assert!(Strategy::close(p[&Edge::from(Action::Check)], 0.5));
    }

    #[test]
    fn proportionality() {
        let s = Strategy::build(&[(Action::Fold, 25.0), (Action::Check, 75.0)]);
        let p = s.policy();
        assert!(Strategy::close(p[&Edge::from(Action::Fold)], 0.25));
        assert!(Strategy::close(p[&Edge::from(Action::Check)], 0.75));
    }

    #[test]
    fn density() {
        let s = Strategy::build(&[(Action::Fold, 10.0), (Action::Check, 30.0), (Action::Call(10), 60.0)]);
        let p = s.policy();
        for (e, v) in &p {
            assert!(Strategy::close(s.density(&NlheEdge::from(*e)), *v));
        }
    }

    #[test]
    fn unsupported() {
        let s = Strategy::build(&[(Action::Fold, 50.0), (Action::Check, 50.0)]);
        assert_eq!(s.density(&NlheEdge::from(Action::Call(10))), 0.0);
    }

    #[test]
    fn construction() {
        let i = NlheInfo::random();
        let d: Vec<Decision<NlheEdge>> = i
            .choices()
            .into_iter()
            .map(NlheEdge::from)
            .enumerate()
            .map(|(idx, edge)| Decision::new(edge, (idx + 1).to_f32() * 10.0, idx as u32, 0.0))
            .collect();
        let expected = d.len();
        let s = Strategy::from((i, d));
        assert_eq!(s.info(), &i);
        assert_eq!(s.accumulated().len(), expected);
        assert_eq!(s.visits().len(), expected);
        assert!(Strategy::close(s.sums(), 1.0));
    }

    #[test]
    fn singularity() {
        let s = Strategy::build(&[(Action::Fold, 42.0)]);
        assert!(Strategy::close(s.policy()[&Edge::from(Action::Fold)], 1.0));
    }

    #[test]
    fn support() {
        let s = Strategy::build(&[(Action::Fold, 1.0), (Action::Check, 1.0), (Action::Call(10), 1.0)]);
        assert_eq!(s.support().count(), 3);
    }

    #[test]
    fn positivity() {
        let s = Strategy::build(&[(Action::Fold, 5.0), (Action::Check, 15.0), (Action::Call(10), 80.0)]);
        for &p in s.policy().values() {
            assert!(p > 0.0 && p <= 1.0);
        }
    }
}
