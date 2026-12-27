use super::mock::*;
use crate::*;
use kuhn::*;
use mccfr::units::*;
use mccfr::*;
use monge::Density;

type KuhnNet = MockNet<KuhnInfo>;

impl KuhnNet {
    fn open() -> KuhnInfo {
        Composite::new(KuhnPublic::new(true, History::Open), Rank::J)
    }

    fn sample(iteration: usize, check: Utility, bet: Utility) -> Sample<KuhnInfo, Regret> {
        Sample::new(
            Self::open(),
            iteration,
            Over::from_iter([Scored(KuhnEdge::Check, check), Scored(KuhnEdge::Bet, bet)]),
        )
    }
}

#[test]
fn untrained_plays_uniform() {
    let ref policy = KuhnNet::new(1 << 4).matched(&KuhnNet::open());
    assert_eq!(policy.density(&KuhnEdge::Check), 0.5);
    assert_eq!(policy.density(&KuhnEdge::Bet), 0.5);
}

#[test]
fn fit_is_linearly_weighted_mean() {
    let mut net = KuhnNet::new(1 << 4);
    net.see_regret(KuhnTurn::Player(0), KuhnNet::sample(1, 3., 0.));
    net.see_regret(KuhnTurn::Player(0), KuhnNet::sample(3, -1., 4.));
    net.fit_regret(KuhnTurn::Player(0));
    let ref fitted = net.est_regret(&KuhnNet::open());
    assert_eq!(fitted.density(&KuhnEdge::Check), 0.);
    assert_eq!(fitted.density(&KuhnEdge::Bet), 3.);
}

#[test]
fn nonpositive_advantages_play_argmax() {
    let mut net = KuhnNet::new(1 << 4);
    net.see_regret(KuhnTurn::Player(0), KuhnNet::sample(1, -2., -1.));
    net.fit_regret(KuhnTurn::Player(0));
    let ref policy = net.matched(&KuhnNet::open());
    assert_eq!(policy.density(&KuhnEdge::Check), 0.);
    assert_eq!(policy.density(&KuhnEdge::Bet), 1.);
}
