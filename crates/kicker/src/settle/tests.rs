use super::showdown::*;
use crate::*;
use deuce::*;

impl Showdown {
    fn ace_high() -> Strength {
        Strength::from((Ranking::HighCard(Rank::Ace), Kickers::default()))
    }

    fn one_pair() -> Strength {
        Strength::from((Ranking::OnePair(Rank::Ace), Kickers::default()))
    }

    fn two_pair() -> Strength {
        Strength::from((Ranking::TwoPair(Rank::Ace, Rank::King), Kickers::default()))
    }

    fn triplets() -> Strength {
        Strength::from((Ranking::ThreeOAK(Rank::Ace), Kickers::default()))
    }

    fn the_nuts() -> Strength {
        Strength::from((Ranking::Straight(Rank::Ace), Kickers::default()))
    }
}

#[test]
fn heads_up_showdown() {
    let settlement = Showdown::from(vec![
        Settlement::from((100, State::Betting, Showdown::ace_high())),
        Settlement::from((100, State::Betting, Showdown::one_pair())),
    ])
    .settle();
    assert_eq!(settlement[0].pnl().reward(), 0);
    assert_eq!(settlement[1].pnl().reward(), 200);
}

#[test]
fn winners_folded() {
    let settlement = Showdown::from(vec![
        Settlement::from((050, State::Folding, Showdown::the_nuts())),
        Settlement::from((100, State::Betting, Showdown::two_pair())),
        Settlement::from((075, State::Folding, Showdown::the_nuts())),
        Settlement::from((100, State::Betting, Showdown::one_pair())),
    ])
    .settle();
    assert_eq!(settlement[0].pnl().reward(), 0);
    assert_eq!(settlement[1].pnl().reward(), 325);
    assert_eq!(settlement[2].pnl().reward(), 0);
    assert_eq!(settlement[3].pnl().reward(), 0);
}

#[test]
fn multiway_pot_split() {
    let settlement = Showdown::from(vec![
        Settlement::from((100, State::Betting, Showdown::two_pair())),
        Settlement::from((100, State::Betting, Showdown::two_pair())),
        Settlement::from((100, State::Betting, Showdown::one_pair())),
    ])
    .settle();
    assert_eq!(settlement[0].pnl().reward(), 150);
    assert_eq!(settlement[1].pnl().reward(), 150);
    assert_eq!(settlement[2].pnl().reward(), 0);
}

#[test]
fn multiway_winner_takes_all() {
    let settlement = Showdown::from(vec![
        Settlement::from((200, State::Betting, Showdown::the_nuts())),
        Settlement::from((150, State::Shoving, Showdown::triplets())),
        Settlement::from((200, State::Betting, Showdown::two_pair())),
        Settlement::from((100, State::Shoving, Showdown::one_pair())),
        Settlement::from((050, State::Folding, Showdown::the_nuts())),
    ])
    .settle();
    assert_eq!(settlement[0].pnl().reward(), 700);
    assert_eq!(settlement[1].pnl().reward(), 0);
    assert_eq!(settlement[2].pnl().reward(), 0);
    assert_eq!(settlement[3].pnl().reward(), 0);
    assert_eq!(settlement[4].pnl().reward(), 0);
}

#[test]
fn multiway_all_in_with_uneven_stacks() {
    let settlement = Showdown::from(vec![
        Settlement::from((150, State::Shoving, Showdown::the_nuts())),
        Settlement::from((200, State::Shoving, Showdown::triplets())),
        Settlement::from((350, State::Shoving, Showdown::one_pair())),
        Settlement::from((050, State::Shoving, Showdown::ace_high())),
    ])
    .settle();
    assert_eq!(settlement[0].pnl().reward(), 500);
    assert_eq!(settlement[1].pnl().reward(), 100);
    assert_eq!(settlement[2].pnl().reward(), 150);
    assert_eq!(settlement[3].pnl().reward(), 0);
}

#[test]
fn multiway_all_in_with_side_pot() {
    let settlement = Showdown::from(vec![
        Settlement::from((050, State::Shoving, Showdown::the_nuts())),
        Settlement::from((100, State::Shoving, Showdown::triplets())),
        Settlement::from((150, State::Betting, Showdown::one_pair())),
        Settlement::from((150, State::Betting, Showdown::ace_high())),
    ])
    .settle();
    assert_eq!(settlement[0].pnl().reward(), 200);
    assert_eq!(settlement[1].pnl().reward(), 150);
    assert_eq!(settlement[2].pnl().reward(), 100);
    assert_eq!(settlement[3].pnl().reward(), 0);
}

#[test]
fn singular_all_in_with_side_pot() {
    let settlement = Showdown::from(vec![
        Settlement::from((050, State::Shoving, Showdown::two_pair())),
        Settlement::from((100, State::Betting, Showdown::one_pair())),
        Settlement::from((100, State::Betting, Showdown::ace_high())),
    ])
    .settle();
    assert_eq!(settlement[0].pnl().reward(), 150);
    assert_eq!(settlement[1].pnl().reward(), 100);
    assert_eq!(settlement[2].pnl().reward(), 0);
}

#[test]
fn singular_all_in_with_side_pot_split() {
    let settlement = Showdown::from(vec![
        Settlement::from((050, State::Shoving, Showdown::the_nuts())),
        Settlement::from((100, State::Betting, Showdown::two_pair())),
        Settlement::from((100, State::Betting, Showdown::two_pair())),
    ])
    .settle();
    assert_eq!(settlement[0].pnl().reward(), 150);
    assert_eq!(settlement[1].pnl().reward(), 50);
    assert_eq!(settlement[2].pnl().reward(), 50);
}

#[test]
fn last_man_standing() {
    let settlement = Showdown::from(vec![
        Settlement::from((050, State::Folding, Showdown::the_nuts())),
        Settlement::from((100, State::Betting, Showdown::ace_high())),
        Settlement::from((075, State::Folding, Showdown::the_nuts())),
        Settlement::from((025, State::Folding, Showdown::the_nuts())),
    ])
    .settle();
    assert_eq!(settlement[0].pnl().reward(), 0);
    assert_eq!(settlement[1].pnl().reward(), 250);
    assert_eq!(settlement[2].pnl().reward(), 0);
    assert_eq!(settlement[3].pnl().reward(), 0);
}
