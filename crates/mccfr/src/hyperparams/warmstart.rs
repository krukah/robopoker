/// Warmstart parameters for seeding subgame-local CFR profiles from a
/// blueprint profile.
///
/// Read by [`crate::Profile::warmstart`] when synthesizing
/// iteration-count-agnostic prior weights.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WarmstartHyperParams {
    prior_strength: u64,
}

impl WarmstartHyperParams {
    #[must_use]
    pub fn new(prior_strength: u64) -> Self {
        Self { prior_strength }
    }

    /// Effective number of training iterations the blueprint prior
    /// represents when warmstarting a subgame profile.
    #[must_use]
    pub fn prior_strength(&self) -> u64 {
        self.prior_strength
    }
}

impl Default for WarmstartHyperParams {
    fn default() -> Self {
        Self {
            // Effective number of training iterations the blueprint prior represents.
            prior_strength: 1 << 14,
        }
    }
}

pokerkit::hyperparams!(WarmstartHyperParams);
