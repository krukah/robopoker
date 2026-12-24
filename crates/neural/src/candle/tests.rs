use super::net::*;
use crate::tests::fixture::*;
use crate::*;
use kuhn::*;
use mccfr::*;
use monge::Density;
use roshambo::*;

type KuhnNet = CfrNet<KuhnEmbedder>;

impl KuhnNet {
    fn open() -> KuhnInfo {
        Composite::new(KuhnPublic::new(true, History::Open), Rank::J)
    }
}

#[test]
fn untrained_plays_uniform() {
    let ref policy = KuhnNet::default().matched(&KuhnNet::open());
    assert_eq!(policy.density(&KuhnEdge::Check), 0.5);
    assert_eq!(policy.density(&KuhnEdge::Bet), 0.5);
}

#[test]
fn regret_fit_reaches_the_weighted_mean() {
    let mut net = KuhnNet::default();
    let row = |t, check, bet| {
        Sample::new(KuhnNet::open(), t, Over::new(vec![(KuhnEdge::Check, check), (KuhnEdge::Bet, bet)]))
    };
    net.see_regret(KuhnTurn::Player(0), row(1, 3., 0.));
    net.see_regret(KuhnTurn::Player(0), row(3, -1., 4.));
    net.fit_regret(KuhnTurn::Player(0));
    let ref fitted = net.est_regret(&KuhnNet::open());
    assert!(fitted.density(&KuhnEdge::Check).abs() < 0.1, "{fitted:?}");
    assert!((fitted.density(&KuhnEdge::Bet) - 3.).abs() < 0.1, "{fitted:?}");
}

#[test]
fn strategy_fit_reaches_the_weighted_mean() {
    let mut net = KuhnNet::default();
    let row = |t, check, bet| {
        Sample::new(KuhnNet::open(), t, Over::new(vec![(KuhnEdge::Check, check), (KuhnEdge::Bet, bet)]))
    };
    net.see_strategy(row(1, 1., 0.));
    net.see_strategy(row(3, 0., 1.));
    net.fit_strategy();
    let ref fitted = net.est_strategy(&KuhnNet::open());
    assert!((fitted.density(&KuhnEdge::Bet) - 0.75).abs() < 0.05, "{fitted:?}");
}

#[test]
fn saved_strategy_loads_back() {
    let dir = std::env::temp_dir().join(format!("cfrnet-{}", std::process::id()));
    let mut net = KuhnNet::default();
    net.see_strategy(Sample::new(KuhnNet::open(), 1, Over::new(vec![(KuhnEdge::Check, 0.3), (KuhnEdge::Bet, 0.7)])));
    net.fit_strategy();
    net.save(&dir).expect("save");
    let loaded = KuhnNet::load(KuhnEmbedder, CPU::default(), &dir).expect("load");
    std::fs::remove_dir_all(&dir).expect("clean up");
    let saved = net.est_strategy(&KuhnNet::open());
    let read = loaded.est_strategy(&KuhnNet::open());
    assert!(saved.iter().zip(read.iter()).all(|(a, b)| a == b), "{saved:?} vs {read:?}");
}

// lint:allow(test-ignore) trains real networks for minutes, run by hand
/// Held to the table-backed loop's bound, so it fails while the nets lag the tables: one
/// release run landed on gap 0.0345 against the tables' 0.0019.
#[test]
#[ignore = "trains real networks: minutes in release; fails today, gap 0.0345 > 0.005"]
fn rps_matches_nash() {
    let net = CfrNet::<RpsEmbedder>::default();
    let solver = DeepCfr::<RpsEncoder, _, ExternalSampling>::new(RpsEncoder, net).solve(1 << 12);
    let gap = RpsNash::gap(|turn, edge| solver.profile().averaged_policy(&turn, &edge));
    assert!(gap < 0.005, "off the (0.4, 0.4, 0.2) equilibrium by {gap:.4}");
}

// lint:allow(test-ignore) trains real networks for minutes, run by hand
/// Held to the table-backed loop's bounds, so it fails while the nets lag the tables: one
/// release run played Q|Open Check at 0.78 where equilibrium always checks.
#[test]
#[ignore = "trains real networks for ten minutes in release; fails today on Q|Open Check"]
fn kuhn_matches_nash() {
    let net = KuhnNet::default();
    let solver = DeepCfr::<KuhnEncoder, _, ExternalSampling>::new(KuhnEncoder, net).solve(1 << 12);
    let e = solver.exploitability();
    let strays = KuhnNash::strays(|info, edge| solver.profile().averaged_policy(info, edge), 0.03);
    assert!(strays.is_empty(), "{strays:#?}");
    assert!(e < 0.015, "exploitability {e:.4} >= 0.015");
}
