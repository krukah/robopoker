use pokerkit::Probability;
use pokerkit::Utility;

/// Saturation floor of the regret blend.
pub const FLOOR: f64 = 0.5;

/// Pot-ratio domain of the raise gradient.
pub const RANGE: (f64, f64) = (0.25, 4.0);

/// Namespace for the paint routines.
pub(crate) struct Paint;

impl Paint {
    /// Raise-to-all-in gradient over pot ratio for the hex worlds; [`Css`] mixes the same span in the browser.
    pub(crate) fn grade(low: (u32, u32, u32), high: (u32, u32, u32), ratio: Probability) -> String {
        let ratio = f64::from(ratio).clamp(RANGE.0, RANGE.1);
        Paint::blend(low, high, (ratio - RANGE.0) / (RANGE.1 - RANGE.0))
    }

    /// Diverging regret hue from a neutral base, saturation floored so even small updates read as colored.
    pub(crate) fn regret(base: (u32, u32, u32), gain: (u32, u32, u32), loss: (u32, u32, u32), by: Utility) -> String {
        let tint = if by >= 0.0 { gain } else { loss };
        Paint::blend(base, tint, FLOOR + (1.0 - FLOOR) * f64::from(by.abs().min(1.0)))
    }

    pub(crate) fn blend(base: (u32, u32, u32), tint: (u32, u32, u32), t: f64) -> String {
        let mix = |a: u32, b: u32| (f64::from(a) + t * (f64::from(b) - f64::from(a))) as u32;
        format!("#{:02X}{:02X}{:02X}", mix(base.0, tint.0), mix(base.1, tint.1), mix(base.2, tint.2))
    }
}
