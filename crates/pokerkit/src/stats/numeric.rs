/// Numeric helpers shared by the summary statistics.
pub struct Numeric;
impl Numeric {
    /// A hand or action count as a float for averaging.
    #[allow(
        clippy::cast_precision_loss,
        reason = "exact below 2^24; beyond that a weight only needs f32 precision"
    )]
    pub fn count(n: usize) -> f32 {
        n as f32
    }

    /// A chip amount from a float, truncating toward zero and saturating
    /// at the `Chips` bounds, exactly as an `as` cast does.
    #[allow(clippy::cast_possible_truncation, reason = "truncation is the intended rounding")]
    pub fn chips(x: f32) -> crate::Chips {
        x as crate::Chips
    }

    pub fn ratio(num: f32, den: f32) -> f32 {
        if den > 0.0 { num / den } else { 0.0 }
    }

    /// Approximate standard normal CDF using the Abramowitz & Stegun formula.
    pub fn erf(x: f32) -> f32 {
        const A: f32 = 0.231_641_9;
        const B: f32 = 0.398_942_3;
        const C: f32 = 0.319_381_5;
        const D: f32 = -0.356_563_8;
        const E: f32 = 1.781_478;
        const F: f32 = -1.821_256;
        const G: f32 = 1.330_274;
        let t = 1.0 / (1.0 + A * x.abs());
        let d = B * (-x * x / 2.0).exp();
        let p = d * t * (C + t * (D + t * (E + t * (F + t * G))));
        if x > 0.0 { 1.0 - p } else { p }
    }
}
