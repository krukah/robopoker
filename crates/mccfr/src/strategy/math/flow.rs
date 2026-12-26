use crate::units::*;
use crate::*;

impl<T> Flow for T where T: Profile + Clock {}

/// Counterfactual regret minimization math: regret matching, reach
/// probabilities, expected values, regret/policy vectors.
///
/// Blanket-implemented, never implemented directly: the math is a *gift* derived
/// from having both [`Profile`] (accumulated regrets/weights) and [`Clock`]
/// (walker identity, sampling parameters), so it adds no required methods.
pub trait Flow: Profile + Clock {
    /// Regret normalization constant for regret-matching denominator.
    fn regret_denom(&self, info: &InfoOf<Self>) -> Utility {
        info.menu().map(|ref e| self.regret(info, e)).sum::<Utility>()
    }

    /// Sampling normalization constant including smoothing pseudocount.
    fn weight_denom(&self, info: &InfoOf<Self>) -> Mass {
        info.menu().map(|ref e| self.sampling_mass(info, e)).sum::<Mass>() + Mass::from(self.smoothing())
    }

    /// Unnormalized exploration weight for one edge: `max(ε, (σ(a)/τ + β) / (Σσ + β))`.
    /// `denom` is [`Self::weight_denom`], hoisted so full-infoset callers compute it once.
    /// Sums to `Z ≥ 1` over an infoset; divide by that sum to get a probability.
    fn sampling_weight(&self, info: &InfoOf<Self>, edge: &EdgeOf<Self>, denom: Mass) -> Probability {
        let mass = self.sampling_mass(info, edge) / Mass::from(self.temperature()) + Mass::from(self.smoothing());
        ((mass / denom) as Probability).max(self.curiosity())
    }

    /// The constants behind any edge's sampling probability, which is
    /// `sampling_weight(info, edge, mass) / total`.
    fn exploration(&self, info: &InfoOf<Self>) -> Exploration {
        let mass = self.weight_denom(info);
        Exploration::new(mass, info.menu().map(|ref e| self.sampling_weight(info, e, mass)).sum())
    }

    /// The external sampling distribution: exploration weights normalized over the infoset.
    fn sampling_strategy(&self, info: &InfoOf<Self>) -> Over<EdgeOf<Self>, Policy> {
        let denom = self.exploration(info);
        info.menu()
            .map(|e| Scored(e, self.sampling_weight(info, &e, denom.mass()) / denom.total()))
            .collect()
    }

    /// Calculate immediate policy via regret matching for a single edge.
    /// Prefer `iterated_strategy` when multiple edges needed.
    fn instant_policy(&self, info: &InfoOf<Self>, edge: &EdgeOf<Self>) -> Probability {
        self.regret(info, edge) / self.regret_denom(info)
    }

    /// Normalized probability the external sampler [`Draw`]s `edge`, so the correct importance
    /// term for reaches.
    /// Prefer `sampling_strategy` when multiple edges needed.
    fn sampling(&self, info: &InfoOf<Self>, edge: &EdgeOf<Self>) -> Probability {
        let denom = self.exploration(info);
        self.sampling_weight(info, edge, denom.mass()) / denom.total()
    }

    /// Fused regret + expected value for an infoset: one DFS per root yields the
    /// action values from which both are derived, avoiding a second traversal.
    fn dfs(&self, infoset: &InfoSet<Self::F>) -> Gains<EdgeOf<Self>> {
        let denom = self.regret_denom(infoset.head().info());
        infoset.span().fold(Gains::default(), |gains, ref root| {
            let reach = self.ancestor_reach(root);
            let values = root
                .children()
                .map(|Child(edge, ref node)| Scored(*edge, reach * self.recursed_value(root, node, Reach::default())))
                .collect::<Over<_, Regret>>();
            let payoff = values
                .iter()
                .map(|Scored(edge, value)| self.regret(root.info(), edge) / denom * value)
                .sum::<Utility>();
            gains.learn(values, payoff)
        })
    }

    /// Immediate policy from current regrets by regret matching:
    /// `pi(a) = max(regret(a), e) / sum max(regret, e)`.
    fn policy_vector(&self, infoset: &InfoSet<Self::F>) -> Over<EdgeOf<Self>, Policy> {
        self.iterated_strategy(&infoset.info())
    }

    /// Constant factor for a root: the odds the others played toward it, over the odds they were
    /// sampled doing so.
    fn ancestor_reach(&self, root: &Node<Self::F>) -> Utility {
        root.decisions()
            .filter(|choice| choice.turn() != self.walker())
            .fold(Reach::default(), |reach, choice| {
                reach.step(
                    self.instant_policy(choice.info(), choice.edge()),
                    self.sampling(choice.info(), choice.edge()),
                )
            })
            .ratio()
    }

    /// `Σ_leaves [ payoff * pi_rel / pi_smp ]`, where `pi_rel` is relative reach
    /// (all non-chance) and `pi_smp` is sampling reach below root (non-chance,
    /// non-walker).
    ///
    /// Reach accumulates during descent, avoiding a per-leaf upward path walk.
    fn recursed_value(&self, root: &Node<Self::F>, node: &Node<Self::F>, reach: Reach) -> Utility {
        if node.width() == 0 {
            return reach.ratio() * self.terminal_value(node, root.game().turn());
        }
        let info = node.info();
        let chance = node.game().turn() == <TurnOf<Self>>::chance();
        let walker = node.game().turn() == self.walker();
        let policy = (!chance).then(|| self.regret_denom(info));
        let sample = (!chance && !walker).then(|| self.exploration(info));
        node.children()
            .map(|Child(edge, ref child)| {
                self.recursed_value(
                    root,
                    child,
                    reach.step(
                        policy.map_or(1.0, |denom| self.regret(info, edge) / denom),
                        sample.map_or(1.0, |denom| self.sampling_weight(info, edge, denom.mass()) / denom.total()),
                    ),
                )
            })
            .sum()
    }

    /// Deterministic RNG seeded by epoch, info set, and tree identity.
    /// Ensures the same edge is sampled for the same info set within
    /// a given epoch, while remaining unique across trees in a batch.
    fn rng(&self, node: &Node<Self::F>) -> rand::rngs::SmallRng {
        use rand::SeedableRng;
        use std::collections::hash_map::DefaultHasher;
        use std::hash::Hash;
        use std::hash::Hasher;
        let ref mut hasher = DefaultHasher::new();
        self.t().hash(hasher);
        node.info().hash(hasher);
        node.seed().hash(hasher);
        rand::rngs::SmallRng::seed_from_u64(hasher.finish())
    }
}
