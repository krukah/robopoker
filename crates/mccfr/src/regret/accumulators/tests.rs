use super::*;

/// Visit `k` ends up weighing `(k+1)/(n+1)`, and the regret an edge started from `1/(n+1)`.
#[test]
fn linear_weighs_a_visit_by_its_number() {
    let regret = (1..=9).fold(100.0, |net, visit| LinearRegret::accumulate(net, visit as Utility, visit));
    let linear = (1..=9).map(|k| f64::from(k * (k + 1))).sum::<Accrual>();
    assert!((regret - (100.0 + linear) / 10.0).abs() < 1e-9);
}

/// A constant regret has itself for a mean, however the visits weigh.
#[test]
fn additive_schedules_average_a_constant_to_itself() {
    fn mean<R>(visits: u64) -> Utility
    where
        R: Additive,
    {
        R::mean((1..=visits).fold(0.0, |net, visit| R::accumulate(net, 3.0, visit)), visits)
    }
    [1, 2, 10, 1000]
        .into_iter()
        .flat_map(|visits| [mean::<LinearRegret>(visits), mean::<SummedRegret>(visits)])
        .for_each(|mean| assert!((mean - 3.0).abs() < 1e-5));
}

/// Past t = 2^24 the f32 discount `t / (t + 1)` is exactly 1.0, and even an exact factor
/// moves an f32 regret by less than half an ulp.
#[test]
fn discount_still_applies_past_f32_visits() {
    let visit = 1_660_000_000;
    let t = visit as f32;
    assert_eq!(t / (t + 1.0), 1.0);
    let regret = 1000.0;
    let discounted = LinearRegret::accumulate(regret, 0.0, visit);
    assert!(discounted < regret);
    assert!((regret - discounted - regret / (visit as Accrual + 1.0)).abs() < 1e-9);
}
