use super::duel::*;
use crate::tests::fixture::*;
use crate::*;
use deuce::*;
use kicker::*;

const DEAL: &str = "'d dh p1 TcQc', 'd dh p2 8s4c', 'd dh p3 9c3d', \
                    'd dh p4 Ah4h', 'd dh p5 Th5s', 'd dh p6 6c7s'";

impl Duel {
    fn spots(actions: &str) -> Vec<Spot> {
        let text = format!(
            "variant = 'NT'\nantes = [0, 0, 0, 0, 0, 0]\n\
             blinds_or_straddles = [50, 100, 0, 0, 0, 0]\nmin_bet = 100\n\
             starting_stacks = [10000, 10000, 10000, 10000, 10000, 10000]\n\
             actions = [{DEAL}, {actions}]\n"
        );
        let record = crate::Parse::parse(&text, "test").unwrap();
        crate::Spot::spots(&record, &crate::Replay::replay(&record).unwrap()).expect("reduces")
    }

    /// Button opens, big blind calls, both check the flop, big blind bets the
    /// turn and the button folds. The river is never dealt.
    fn worked() -> Vec<Spot> {
        Self::spots(
            "'p3 f', 'p4 f', 'p5 f', 'p6 cbr 225', 'p1 f', 'p2 cc', \
             'd db 7d5h9d', 'p2 cc', 'p6 cc', 'd db 2s', 'p2 cbr 250', 'p6 f'",
        )
    }
}

#[test]
fn a_world_completes_the_board_the_log_left_short() {
    let spot = &Duel::worked()[2];
    assert_eq!(spot.board().len(), 4, "the log stopped on the turn");
    for world in Duel::worlds(spot, 8, 1) {
        assert_eq!(world.board().len(), Duel::full());
        assert_eq!(&world.board()[..4], spot.board(), "the logged cards are kept");
    }
}

/// A sampled river must not be a card somebody is already holding.
#[test]
fn sampled_cards_never_collide_with_the_deal() {
    let spot = &Duel::worked()[2];
    let dead = spot
        .holes()
        .iter()
        .flat_map(|h| Vec::<Card>::from(Hand::from(*h)))
        .chain(spot.board().iter().copied())
        .collect::<Vec<_>>();
    for world in Duel::worlds(spot, 64, 7) {
        for card in world.board() {
            assert!(
                dead.iter().filter(|c| *c == card).count() <= usize::from(spot.board().contains(card)),
                "{card} was already in play",
            );
        }
    }
}

#[test]
fn worlds_are_deterministic_in_the_seed() {
    let spot = &Duel::worked()[2];
    assert_eq!(Duel::worlds(spot, 8, 3), Duel::worlds(spot, 8, 3));
    assert_ne!(Duel::worlds(spot, 8, 3), Duel::worlds(spot, 8, 4));
}

/// The board was run out in full, so there is nothing left to sample and one
/// world says everything sixty-four would.
#[test]
fn a_finished_board_collapses_to_a_single_world() {
    let spots = Duel::spots(
        "'p3 f', 'p4 f', 'p5 f', 'p6 cbr 225', 'p1 f', 'p2 cc', \
         'd db 7d5h9d', 'p2 cc', 'p6 cc', 'd db 2s', 'p2 cc', 'p6 cc', \
         'd db Kh', 'p2 cc', 'p6 cc'",
    );
    let spot = spots.last().unwrap();
    assert_eq!(spot.board().len(), Duel::full());
    assert_eq!(Duel::worlds(spot, 64, 0).len(), 1);
}

/// Every rollout has to reach a terminal node and settle, or the value is a
/// silent zero.
#[test]
fn a_rollout_reaches_a_showdown() {
    let spot = &Duel::worked()[0];
    let ref worlds = Duel::worlds(spot, 4, 11);
    let duel = Duel::play(&Passive, spot, worlds, 11).expect("scored");
    assert_eq!(duel.theirs().worlds(), worlds.len());
    assert_eq!(duel.ours().worlds(), worlds.len());
    assert_eq!(duel.theirs().misses(), 0);
}

/// Both branches open with the same action here, so common random numbers
/// have to drive the difference to exactly zero — not merely close to it.
#[test]
fn identical_branches_cancel_exactly() {
    let spot = &Duel::worked()[0];
    assert_eq!(spot.edge(), Edge::Check, "the log checked");
    let duel = Duel::play(&Passive, spot, &Duel::worlds(spot, 16, 5), 5).expect("scored");
    assert_eq!(duel.chosen(), Edge::Check, "and so does a passive strategy");
    assert_eq!(duel.delta(), 0.0);
}

/// Our side is a mixture over every legal action, so it costs one rollout
/// per action rather than one per world.
#[test]
fn our_side_scores_every_action_not_a_sample() {
    let spot = &Duel::worked()[0];
    let ref worlds = Duel::worlds(spot, 4, 5);
    let duel = Duel::play(&Mixed, spot, worlds, 5).expect("scored");
    assert_eq!(duel.theirs().worlds(), worlds.len());
    assert_eq!(duel.ours().worlds(), 2 * worlds.len(), "Mixed offers two edges");
}

/// The term where the mixture's action *is* what they played has to vanish exactly.
#[test]
fn the_matching_term_of_the_mixture_cancels_to_the_bit() {
    let spot = &Duel::worked()[0];
    let ref worlds = Duel::worlds(spot, 16, 5);
    assert_eq!(spot.edge(), Edge::Check, "the log checked");
    let theirs = Duel::wager(&Mixed, spot, worlds, 5, spot.played(), 1.0);
    let mirror = Duel::wager(&Mixed, spot, worlds, 5, spot.played(), 0.25);
    assert_eq!(theirs.value(), mirror.value(), "weight must not move the mean");
    assert_eq!(Duel::play(&Mixed, spot, worlds, 5).expect("scored").theirs().value(), theirs.value());
}

/// A strategy that never deviates has nothing to gain from deviating.
#[test]
fn identical_strategies_cancel_exactly() {
    let spot = &Duel::worked()[0];
    let duel = Duel::play(&Passive, spot, &Duel::worlds(spot, 16, 5), 5).expect("scored");
    assert_eq!(duel.delta(), 0.0);
}

/// A strategy with nothing to say still produces a number, and says so.
#[test]
fn a_silent_strategy_is_counted_not_hidden() {
    let spot = &Duel::worked()[0];
    assert!(Duel::play(&Mute, spot, &Duel::worlds(spot, 2, 0), 0).is_none(), "no chosen edge");
    let wager = Duel::wager(&Mute, spot, &Duel::worlds(spot, 2, 0), 0, spot.played(), 1.0);
    assert_eq!(wager.worlds(), 2);
    assert!(wager.misses() > 0);
}

#[test]
fn the_ledger_averages_and_scales() {
    let ledger = [1.0, 2.0, 3.0, 4.0]
        .map(Duel::synthetic)
        .into_iter()
        .collect::<Ledger>();
    assert_eq!(ledger.n(), 4);
    assert_eq!(ledger.delta(), 2.5);
    assert_eq!(ledger.per_hundred(), 250.0);
}

/// A constant gain has no spread, so `t` cannot be computed from it; a noisy
/// one straddling zero has to land well inside the believable range.
#[test]
fn t_separates_a_signal_from_noise() {
    let steady = (0..64).map(|_| Duel::synthetic(1.0)).collect::<Ledger>();
    let noisy = (0..64)
        .map(|i| Duel::synthetic(if i % 2 == 0 { 1.0 } else { -1.0 }))
        .collect::<Ledger>();
    assert_eq!(steady.stderr(), 0.0);
    assert_eq!(noisy.delta(), 0.0);
    assert!(noisy.t().abs() < 2.0);
}
