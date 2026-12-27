use super::*;
use kicker::*;
use mccfr::units::EPSILON;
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
    visits: BTreeMap<Edge, u64>,
    payoff: f32,
}

impl Strategy {
    /// The information set this strategy applies to.
    pub fn info(&self) -> &NlheInfo {
        &self.info
    }

    /// Raw accumulated probability mass per action.
    pub fn accumulated(&self) -> &BTreeMap<Edge, Probability> {
        &self.accumulated
    }

    /// Encounter visits per action.
    pub fn visits(&self) -> &BTreeMap<Edge, u64> {
        &self.visits
    }

    /// Expected value of this information set, stored as an incremental mean.
    pub fn payoff(&self) -> f32 {
        self.payoff
    }

    /// Normalized action probabilities, floored so no weight is zero.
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
    /// `BTreeMap` ordering. Shared by [`Strategy::argmax`] and
    /// `parlor`'s `Agent`, so both break ties alike.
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

#[cfg(any(test, feature = "fixtures"))]
impl Strategy {
    /// A strategy of exactly these masses, at a random information set.
    pub fn build(data: &[(Action, Probability)]) -> Self {
        Self {
            info: NlheInfo::random(),
            accumulated: data.iter().map(|(a, p)| (Edge::from(*a), *p)).collect(),
            visits: data.iter().map(|(a, _)| (Edge::from(*a), 0u64)).collect(),
            payoff: 0.0,
        }
    }
}
