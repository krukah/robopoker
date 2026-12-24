use super::super::cfr::*;
use crate::*;
use kuhn::*;
use mccfr::*;
use roshambo::*;

type KuhnNet = MockNet<KuhnInfo>;

/// Bounds sit about 1.6x above the worst of 40 seeds at 2^12 (exploitability 0.0096, pure
/// miss 0.013); per-action mixed checks wander up to 0.09 and are left to exploitability.
#[test]
fn kuhn_matches_nash() {
    let solver = DeepCfr::<KuhnEncoder, KuhnNet, ExternalSampling>::default().solve(1 << 12);
    let e = solver.exploitability();
    assert!(e < 0.015, "exploitability {e:.4} >= 0.015");
    let strays = KuhnNash::strays(|info, edge| solver.profile().averaged_policy(info, edge), 0.03);
    assert!(strays.is_empty(), "{strays:#?}");
}

/// RPS has no chance, so this run is deterministic: gap 0.0019 at 2^12.
#[test]
fn rps_matches_nash() {
    let solver = DeepCfr::<RpsEncoder, MockNet<RpsTurn>, ExternalSampling>::default().solve(1 << 12);
    let gap = RpsNash::gap(|turn, edge| solver.profile().averaged_policy(&turn, &edge));
    assert!(gap < 0.005, "off the (0.4, 0.4, 0.2) equilibrium by {gap:.4}");
}
