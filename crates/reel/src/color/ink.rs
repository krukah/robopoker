use super::*;
use pokerkit::Utility;

/// The dark register as concrete hex: the krukah design system's dark tokens
/// (krukah/design/tokens.json), as the site maps them.
/// Black stock, grey hairlines, data from the seven-hue ramp.
pub struct Ink;

impl Ink {
    /// Categorical cycle for games outside the poker vocabulary: the ramp's line step.
    pub const CYCLE: [&str; 4] = ["#67bb75", "#64a9f3", "#d6963b", "#eb8376"];

    /// Anchors of the raise gradient and the regret blend: fold, raise, call and all-in inks.
    pub const BLEND: [(u32, u32, u32); 4] = [(118, 118, 118), (214, 150, 59), (100, 169, 243), (235, 131, 118)];
}

impl Palette for Ink {
    fn bg(&self) -> String {
        "#000000".into()
    }

    fn fg(&self) -> String {
        "#f2f2f2".into()
    }

    fn muted(&self) -> String {
        "#a8a8a8".into()
    }

    fn border(&self) -> String {
        "#262626".into()
    }

    fn inverse(&self) -> String {
        "#000000".into()
    }

    fn ground(&self) -> String {
        "#000000".into()
    }

    fn stripe(&self) -> String {
        "rgba(255, 255, 255, 0.02)".into()
    }

    fn felt(&self) -> String {
        "#0f2813".into()
    }

    fn pocket(&self) -> String {
        "#0a0a0a".into()
    }

    fn settle(&self) -> String {
        "#241c37".into()
    }

    fn white(&self) -> String {
        "#fafafa".into()
    }

    fn black(&self) -> String {
        "#111111".into()
    }

    fn red(&self) -> String {
        "#c65a4f".into()
    }

    fn gold(&self) -> String {
        "#ac93ec".into()
    }

    fn observed(&self) -> String {
        "#eb8376".into()
    }

    fn range(&self) -> String {
        "#f2f2f2".into()
    }

    fn action(&self, deed: Deed) -> String {
        match deed {
            Deed::Draw => self.felt(),
            Deed::Fold => "#767676".into(),
            Deed::Check => "#67bb75".into(),
            Deed::Call => "#64a9f3".into(),
            Deed::Open => "#d6963b".into(),
            Deed::Raise(ratio) => Paint::grade(Self::BLEND[1], Self::BLEND[3], ratio),
            Deed::Shove => "#eb8376".into(),
            Deed::Nth(i) => Self::CYCLE[i % Self::CYCLE.len()].into(),
        }
    }

    fn regret(&self, gain: Utility) -> String {
        Paint::regret(Self::BLEND[0], Self::BLEND[1], Self::BLEND[2], gain)
    }
}
