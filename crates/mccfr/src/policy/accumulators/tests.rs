use super::linear::*;
use super::*;

/// A hot infoset's edge sat at exactly 2^55 after 1.66e9 epochs: in f32 the next
/// increment of 1.66e9 is under half the 2^32 spacing there and rounds away.
#[test]
fn mass_keeps_absorbing_past_f32_saturation() {
    let epoch = 1_660_000_000;
    let mass = Mass::from(2f32.powi(55));
    assert_eq!(2f32.powi(55) + epoch as f32, 2f32.powi(55));
    assert_eq!(LinearWeight::accumulate(mass, 1.0, epoch) - mass, epoch as Mass);
}
