use super::super::projection::*;
use crate::*;
use kicker::*;

impl Reduction {
    /// Seats 1 (oop) and 5 (ip) — a big blind versus a button, the corpus's
    /// most common reducible shape.
    fn button(pot: Amount, depth: usize, ip_leads: bool) -> Self {
        Self::sample(1, 5, pot, depth, ip_leads.then_some(5).or(Some(1)).filter(|_| depth > 0))
    }
}

#[test]
fn every_candidate_reaches_a_flop() {
    assert!(!Projection::candidates().is_empty());
    for candidate in Projection::candidates() {
        let game = candidate.actions().iter().fold(Game::root(), |g, a| g.apply(*a));
        assert_eq!(game.turn(), Turn::Chance, "path {:?} does not reach a flop", candidate.actions());
        assert_eq!(game.pot(), candidate.pot());
    }
}

#[test]
fn a_limped_pot_projects_to_a_limp() {
    let p = Projection::project(&Reduction::button(200, 0, false), 100).unwrap();
    assert_eq!(p.raises(), 0);
    assert_eq!(p.aggressor(), None);
    assert_eq!(p.actions(), [Action::Call(1), Action::Check]);
    assert_eq!(p.pot(), 4);
}

/// Button opens, big blind calls, 0.5bb of dead small blind left behind.
/// Ours cannot hold that half blind, so the pot lands one chip light.
#[test]
fn a_button_open_projects_to_a_button_open() {
    let p = Projection::project(&Reduction::button(500, 1, true), 100).unwrap();
    assert_eq!(p.raises(), 1);
    assert_eq!(p.aggressor(), Some(Turn::Choice(0)));
    assert_eq!(p.pot(), 10);
    assert_eq!(p.target(), 10);
    assert_eq!(p.skew(), 0.0);
}

/// The lead outranks the pot: a projection is allowed to miss the size, but
/// not to hand the betting lead to the wrong player.
#[test]
fn the_lead_is_never_traded_for_a_closer_pot() {
    for pot in [300, 500, 900, 1600, 2500] {
        for lead in [true, false] {
            let p = Projection::project(&Reduction::button(pot, 1, lead), 100).unwrap();
            let expect = if lead { Turn::Choice(0) } else { Turn::Choice(1) };
            assert_eq!(p.aggressor(), Some(expect), "pot {pot} lead {lead}");
        }
    }
}

/// Raise count is honoured when the pot does not argue otherwise: an 18bb
/// pot led by the out-of-position player is exactly a heads-up 3-bet pot.
#[test]
fn a_three_bet_pot_keeps_its_raise_count() {
    let p = Projection::project(&Reduction::button(1800, 2, false), 100).unwrap();
    assert_eq!(p.raises(), 2);
    assert_eq!(p.aggressor(), Some(Turn::Choice(1)));
    assert!(p.skew().abs() < 0.15, "skewed {:.1}%", 100.0 * p.skew());
}

/// A raised pot cannot be smaller than an open plus a call, so the sweep starts at 4.5bb —
/// the button min-raising to 2bb, the big blind calling, and the small blind's half blind
#[test]
fn drift_stays_small_across_the_realistic_range() {
    let worst = (450..=4000)
        .step_by(50)
        .flat_map(|pot| [true, false].map(|lead| Projection::project(&Reduction::button(pot, 1, lead), 100).unwrap()))
        .map(|p| (p.skew().abs() * 1000.0) as i64)
        .max()
        .unwrap();
    assert!(worst <= 350, "worst pot skew is {:.1}%", worst as f64 / 10.0);
}

/// The one shape heads-up genuinely cannot hold: a *small* pot led by the out-of-position
/// player.
#[test]
fn a_small_out_of_position_lead_has_no_heads_up_analogue() {
    let tight = Projection::project(&Reduction::button(450, 1, true), 100).unwrap();
    let loose = Projection::project(&Reduction::button(450, 1, false), 100).unwrap();
    assert!(tight.skew().abs() < 0.15, "in position fits: {:.1}%", 100.0 * tight.skew());
    assert!(loose.skew() > 0.25, "out of position cannot: {:.1}%", 100.0 * loose.skew());
    // The bigger the pot, the less the floor bites.
    let big = Projection::project(&Reduction::button(2000, 1, false), 100).unwrap();
    assert!(big.skew().abs() < 0.10, "large pots fit either way: {:.1}%", 100.0 * big.skew());
}
