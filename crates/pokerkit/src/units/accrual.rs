#![allow(dead_code)]

/// Accumulated counterfactual regret: a signed running sum over iterations.
///
/// Wide for the same reason as [`Mass`](super::Mass). Linear CFR discounts it by `t / (t + 1)`
/// every update, a change of `1 / (t + 1)`: past t = 2^24 that factor is exactly 1.0 in f32, and
/// the change it makes is under half an f32 ulp of the sum, so the discount silently stops.
pub type Accrual = f64;
