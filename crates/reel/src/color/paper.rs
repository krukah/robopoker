use super::*;
use pokerkit::Utility;

/// The light register as concrete hex: the krukah design system's light tokens
/// (krukah/design/tokens.json), as the site maps them.
/// White stock, grey hairlines, data from the seven-hue ramp. The default look of
/// the standalone SVG/GIF assets.
pub struct Paper;

impl Paper {
    /// Categorical cycle for games outside the poker vocabulary: the ramp's line step.
    pub const CYCLE: [&str; 4] = ["#38964d", "#3883d1", "#ad720d", "#c65a4f"];

    /// Anchors of the raise gradient and the regret blend: fold, raise, call and all-in inks.
    pub const BLEND: [(u32, u32, u32); 4] = [(107, 107, 107), (173, 114, 13), (56, 131, 209), (198, 90, 79)];
}

impl Palette for Paper {
    fn bg(&self) -> String {
        "#fafafa".into()
    }

    fn fg(&self) -> String {
        "#111111".into()
    }

    fn muted(&self) -> String {
        "#4d4d4d".into()
    }

    fn border(&self) -> String {
        "#d9d9d9".into()
    }

    fn inverse(&self) -> String {
        "#fafafa".into()
    }

    fn ground(&self) -> String {
        "#fafafa".into()
    }

    fn stripe(&self) -> String {
        "rgba(0, 0, 0, 0.025)".into()
    }

    fn felt(&self) -> String {
        "#096125".into()
    }

    fn pocket(&self) -> String {
        "#f0f0f0".into()
    }

    fn settle(&self) -> String {
        "#eeeafc".into()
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
        "#896cc9".into()
    }

    fn observed(&self) -> String {
        "#c65a4f".into()
    }

    fn range(&self) -> String {
        "#111111".into()
    }

    fn action(&self, deed: Deed) -> String {
        match deed {
            Deed::Draw => self.felt(),
            Deed::Fold => "#6b6b6b".into(),
            Deed::Check => "#38964d".into(),
            Deed::Call => "#3883d1".into(),
            Deed::Open => "#ad720d".into(),
            Deed::Raise(ratio) => Paint::grade(Self::BLEND[1], Self::BLEND[3], ratio),
            Deed::Shove => "#c65a4f".into(),
            Deed::Nth(i) => Self::CYCLE[i % Self::CYCLE.len()].into(),
        }
    }

    fn regret(&self, gain: Utility) -> String {
        Paint::regret(Self::BLEND[0], Self::BLEND[1], Self::BLEND[2], gain)
    }
}
