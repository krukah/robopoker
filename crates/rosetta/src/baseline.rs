//! What a street looks like on average, so a bucket can be described by how
//! it differs.
use crate::*;
use pokerkit::*;
use std::collections::BTreeMap;

/// The population-weighted feature frequencies of a whole street.
///
/// Raw frequency is a poor guide to what makes a bucket interesting: nearly every flop is two-
/// tone and nearly every river board has three ranks inside a five-span, so "two-tone board"
/// and "connected board" win frequency contests while saying nothing. **Lift** — how much more
/// often a bucket shows a feature than its street does — says what is actually distinctive.
pub struct Baseline(BTreeMap<Feature, Probability>);

impl Baseline {
    /// How much more often a bucket carries a feature than its street does,
    /// in frequency points.
    pub fn lift(&self, feature: Feature, frequency: Probability) -> Probability {
        frequency - self.frequency(feature)
    }

    /// The street's own rate for a feature.
    pub fn frequency(&self, feature: Feature) -> Probability {
        self.0.get(&feature).copied().unwrap_or_default()
    }

    /// The most distinctive feature of a bucket within a group: the one whose
    /// frequency most exceeds the street's, among those common enough inside
    /// the bucket to be worth saying at all. Ties go to the earlier feature,
    /// which is the more salient one by declaration order.
    pub fn distinguishes(
        &self,
        profile: &Profile,
        group: &[Feature],
        floor: Probability,
    ) -> Option<(Feature, Probability)> {
        group
            .iter()
            .copied()
            .map(|feature| (feature, profile.frequency(feature)))
            .filter(|(_, frequency)| *frequency >= floor)
            .map(|(feature, frequency)| (feature, self.lift(feature, frequency)))
            .fold(None, |best, (feature, lift)| match best {
                Some((_, held)) if held >= lift => best,
                _ => Some((feature, lift)),
            })
    }

    /// Everything a bucket does unusually often, most surprising first —
    /// the description's one-line answer to "what is this bucket *for*".
    pub fn distinctions(
        &self,
        profile: &Profile,
        floor: Probability,
        lift: Probability,
    ) -> Vec<(Feature, Probability)> {
        let mut ranked = Feature::all()
            .iter()
            .copied()
            .map(|feature| (feature, profile.frequency(feature)))
            .filter(|(_, frequency)| *frequency >= floor)
            .map(|(feature, frequency)| (feature, self.lift(feature, frequency)))
            .filter(|(_, over)| *over >= lift)
            .collect::<Vec<_>>();
        ranked.sort_by(|(_, a), (_, b)| b.total_cmp(a));
        ranked
    }
}

impl From<&[Profile]> for Baseline {
    fn from(profiles: &[Profile]) -> Self {
        Self(
            Feature::all()
                .iter()
                .copied()
                .map(|feature| {
                    (
                        feature,
                        profiles
                            .iter()
                            .map(|profile| profile.census().share() * profile.frequency(feature))
                            .sum(),
                    )
                })
                .collect(),
        )
    }
}
