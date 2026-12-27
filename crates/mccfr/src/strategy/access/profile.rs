use crate::units::*;
use crate::*;

/// Read-only access to accumulated regrets, weights, payoffs, and visits.
pub trait Profile: CfrSpec {
    /// how many iterations
    fn t(&self) -> usize;

    /// Sum of positive regrets across all infosets, divided by iterations.
    fn sum_regret(&self) -> Utility;

    fn cum_weight(&self, info: &InfoOf<Self>, edge: &EdgeOf<Self>) -> Mass;
    fn cum_regret(&self, info: &InfoOf<Self>, edge: &EdgeOf<Self>) -> Accrual;
    fn cum_payoff(&self, info: &InfoOf<Self>, edge: &EdgeOf<Self>) -> Utility;
    fn cum_visits(&self, info: &InfoOf<Self>, edge: &EdgeOf<Self>) -> u64;

    /// Optional metrics sink for logging.
    fn metrics(&self) -> Option<&Metrics> {
        None
    }

    /// Accumulated regret floored at `EPSILON`, as regret matching requires.
    fn regret(&self, info: &InfoOf<Self>, edge: &EdgeOf<Self>) -> Utility {
        (self.cum_regret(info, edge) as Utility).max(EPSILON)
    }

    /// Accumulated weight floored at `EPSILON`.
    fn weight(&self, info: &InfoOf<Self>, edge: &EdgeOf<Self>) -> Mass {
        self.cum_weight(info, edge).max(Mass::from(EPSILON))
    }

    /// What opponents' actions are drawn in proportion to.
    fn sampling_mass(&self, info: &InfoOf<Self>, edge: &EdgeOf<Self>) -> Mass {
        self.weight(info, edge)
    }

    /// Historical weighted average strategy (Nash approximation). Override to apply
    /// perturbation.
    fn averaged_strategy(&self, info: &InfoOf<Self>) -> Over<EdgeOf<Self>, Policy> {
        info.menu()
            .map(|e| Scored(e, self.weight(info, &e) as Probability))
            .collect::<Over<_, _>>()
            .normalize()
    }

    /// Current iteration strategy via regret matching.
    fn iterated_strategy(&self, info: &InfoOf<Self>) -> Over<EdgeOf<Self>, Policy> {
        info.menu()
            .map(|e| Scored(e, self.regret(info, &e)))
            .collect::<Over<_, _>>()
            .normalize()
    }

    /// Mean regret of a visit for not having played `edge`, as accumulated under `R`.
    fn mean_regret<R>(&self, info: &InfoOf<Self>, edge: &EdgeOf<Self>) -> Utility
    where
        R: Additive,
    {
        R::mean(self.cum_regret(info, edge), self.cum_visits(info, edge))
    }

    /// Mean value of `edge` over the solve, scaled by how often the others play into the info
    /// set: only ratios between an info set's edges mean anything.
    fn action_value<R>(&self, info: &InfoOf<Self>, edge: &EdgeOf<Self>) -> Utility
    where
        R: Additive,
    {
        self.cum_payoff(info, edge) + self.mean_regret::<R>(info, edge)
    }
}
