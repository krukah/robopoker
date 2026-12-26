use super::super::profile::*;
use crate::tests::fixture::*;
use crate::*;
use kuhn::*;
use mccfr::*;
use monge::Density;

type KuhnNet = Counted<MockNet<KuhnInfo>>;

impl DeepProfile<KuhnNet> {
    fn kuhn() -> Self {
        Self::new(Counted::new(MockNet::new(1 << 4)))
    }

    fn open() -> KuhnInfo {
        Composite::new(KuhnPublic::new(true, History::Open), Rank::J)
    }
}

#[test]
fn one_regret_pass_per_infoset() {
    let ref info = DeepProfile::<KuhnNet>::open();
    let profile = DeepProfile::<KuhnNet>::kuhn();
    info.menu().for_each(|ref e| {
        profile.regret(info, e);
        profile.cum_weight(info, e);
        profile.instant_policy(info, e);
        profile.sampling(info, e);
    });
    profile.iterated_strategy(info);
    assert_eq!(profile.net().regrets(), 1);
}

#[test]
fn one_strategy_pass_per_infoset() {
    let ref info = DeepProfile::<KuhnNet>::open();
    let profile = DeepProfile::<KuhnNet>::kuhn();
    info.menu().for_each(|ref e| {
        profile.averaged_policy(info, e);
    });
    assert_eq!(profile.net().weights(), 1);
}

#[test]
fn net_mut_invalidates() {
    let ref info = DeepProfile::<KuhnNet>::open();
    let mut profile = DeepProfile::<KuhnNet>::kuhn();
    assert_eq!(profile.iterated_strategy(info).density(&KuhnEdge::Bet), 0.5);
    let bet = Over::from_iter([Scored(KuhnEdge::Check, -1.), Scored(KuhnEdge::Bet, 1.)]);
    profile
        .net_mut()
        .see_regret(KuhnTurn::Player(0), Sample::new(*info, 1, bet));
    profile.net_mut().fit_regret(KuhnTurn::Player(0));
    assert_eq!(profile.iterated_strategy(info).density(&KuhnEdge::Bet), 1.);
    assert_eq!(profile.net().regrets(), 2);
}
