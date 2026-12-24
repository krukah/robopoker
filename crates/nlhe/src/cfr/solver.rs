use deuce::Observation;
use pokerkit::*;

/// Helpers shared by the solve paths.
pub(crate) struct Solving;

impl Solving {
    /// Normalize a `(observation, reach)` stream to sum to 1, leaving an
    /// all-zero stream untouched.
    pub(crate) fn normalize(raws: Vec<(Observation, Probability)>) -> Vec<(Observation, Probability)> {
        let total = raws.iter().map(|(_, r)| *r).sum::<Probability>();
        match total {
            0.0 => raws,
            mass => raws.into_iter().map(|(obs, r)| (obs, r / mass)).collect(),
        }
    }
}
