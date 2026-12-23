use pokerkit::*;

/// Namespace for the correction routines.
pub struct Correction;

impl Correction {
    /// Blueprint's weighted average EV: sum of sigma(a) * v(a).
    pub fn strategy_ev(policy: &[(Probability, Utility)]) -> Utility {
        let total = policy.iter().map(|(w, _)| w).sum::<Probability>();
        if total <= 0.0 {
            return 0.0;
        }
        policy.iter().map(|(w, v)| (w / total) * v).sum()
    }

    /// EV of the specific action taken. Falls back to `strategy_ev` if action not found.
    pub fn observed_ev(policy: &[(Probability, Utility)], idx: Option<usize>) -> Utility {
        idx.and_then(|i| policy.get(i))
            .map_or_else(|| Correction::strategy_ev(policy), |(_, v)| *v)
    }

    /// Action-node correction: removes variance from which action was chosen.
    /// Positive when observed action was worse than average; negative when better.
    pub fn action_correction(policy: &[(Probability, Utility)], idx: Option<usize>) -> Utility {
        Correction::strategy_ev(policy) - Correction::observed_ev(policy, idx)
    }

    /// Chance-node correction: removes variance from which cards were dealt.
    /// `avg_baseline`: deal-count-weighted average of per-bucket baselines.
    /// `obs_baseline`: baseline of the bucket the actual deal mapped to.
    pub fn chance_correction(avg_baseline: Utility, obs_baseline: Utility) -> Utility {
        avg_baseline - obs_baseline
    }
}
