use super::linear::*;
use super::*;

/// Past t = 2^24 the f32 discount `t / (t + 1)` is exactly 1.0, and even an exact factor
/// moves an f32 regret by less than half an ulp. The run this was found in sat at t = 1.66e9.
#[test]
fn discount_still_applies_past_f32_epochs() {
    let epoch = 1_660_000_000;
    let t = epoch as f32;
    assert_eq!(t / (t + 1.0), 1.0);
    let regret = 1000.0;
    let discounted = LinearRegret::accumulate(regret, 0.0, epoch);
    assert!(discounted < regret);
    assert!((regret - discounted - regret / (epoch as Accrual + 1.0)).abs() < 1e-9);
}
