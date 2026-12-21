/// A count, epoch, or visit tally read as a float weight.
///
/// Rounding to the nearest float is the intended meaning: these values feed averages, rates,
/// and discount factors, where precision past the mantissa does not matter.
pub trait ToFloat {
    fn to_f32(self) -> f32;
    fn to_f64(self) -> f64;
}

impl ToFloat for usize {
    fn to_f32(self) -> f32 {
        self as f32
    }

    fn to_f64(self) -> f64 {
        self as f64
    }
}

impl ToFloat for u32 {
    fn to_f32(self) -> f32 {
        self as f32
    }

    fn to_f64(self) -> f64 {
        f64::from(self)
    }
}

impl ToFloat for u64 {
    fn to_f32(self) -> f32 {
        self as f32
    }

    fn to_f64(self) -> f64 {
        self as f64
    }
}
