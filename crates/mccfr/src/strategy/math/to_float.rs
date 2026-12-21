/// A count, epoch, or visit tally read as a float weight.
///
/// Rounding to the nearest float is the intended meaning: these values feed averages, rates,
/// and discount factors, where precision past the mantissa does not matter.
pub trait ToFloat {
    fn to_f32(self) -> f32;
    fn to_f64(self) -> f64;
}

impl ToFloat for usize {
    #[allow(clippy::cast_precision_loss, reason = "nearest-f32 rounding is the intended conversion")]
    fn to_f32(self) -> f32 {
        self as f32
    }

    #[allow(clippy::cast_precision_loss, reason = "nearest-f64 rounding is the intended conversion")]
    fn to_f64(self) -> f64 {
        self as f64
    }
}

impl ToFloat for u32 {
    #[allow(clippy::cast_precision_loss, reason = "nearest-f32 rounding is the intended conversion")]
    fn to_f32(self) -> f32 {
        self as f32
    }

    fn to_f64(self) -> f64 {
        f64::from(self)
    }
}

impl ToFloat for u64 {
    #[allow(clippy::cast_precision_loss, reason = "nearest-f32 rounding is the intended conversion")]
    fn to_f32(self) -> f32 {
        self as f32
    }

    #[allow(clippy::cast_precision_loss, reason = "nearest-f64 rounding is the intended conversion")]
    fn to_f64(self) -> f64 {
        self as f64
    }
}
