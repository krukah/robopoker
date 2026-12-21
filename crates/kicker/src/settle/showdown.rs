use crate::*;
use deuce::*;
use pokerkit::Chips;

/// Computes chip distributions at showdown.
///
/// Handles side pots from all-ins, split pots between equal hands, and folded
/// players receiving nothing. Iterates by strength tier: take the strongest
/// unprocessed hand, compute the side pot that tier is eligible for, split it
/// among everyone at that strength, repeat until all chips are distributed.
pub struct Showdown {
    payouts: Vec<Settlement>,
    distributing: Chips,
    distributed: Chips,
    best: Strength,
}

impl From<Vec<Settlement>> for Showdown {
    fn from(payouts: Vec<Settlement>) -> Self {
        Self {
            payouts,
            distributing: 0 as Chips,
            distributed: 0 as Chips,
            best: Strength::from((Ranking::MAX, Kickers::default())),
        }
    }
}

impl Showdown {
    fn payouts(&self) -> &[Settlement] {
        &self.payouts
    }

    fn payouts_mut(&mut self) -> &mut Vec<Settlement> {
        &mut self.payouts
    }

    fn into_payouts(self) -> Vec<Settlement> {
        self.payouts
    }

    fn distributing(&self) -> Chips {
        self.distributing
    }

    fn distributing_mut(&mut self) -> &mut Chips {
        &mut self.distributing
    }

    fn distributed(&self) -> Chips {
        self.distributed
    }

    fn distributed_mut(&mut self) -> &mut Chips {
        &mut self.distributed
    }

    fn best(&self) -> Strength {
        self.best
    }

    fn best_mut(&mut self) -> &mut Strength {
        &mut self.best
    }

    /// Distributes all chips and returns final settlements.
    pub fn settle(mut self) -> Vec<Settlement> {
        'winners: while let Some(strength) = self.strongest() {
            *self.best_mut() = strength;
            while let Some(amount) = self.remaining() {
                *self.distributing_mut() = amount;
                self.distribute();
                if self.is_complete() {
                    break 'winners;
                }
            }
        }
        self.into_payouts()
    }

    fn strongest(&self) -> Option<Strength> {
        self.payouts()
            .iter()
            .filter(|p| p.strength() < &self.best())
            .filter(|p| p.pnl().status() != State::Folding)
            .map(Settlement::strength)
            .max()
            .copied()
    }

    fn remaining(&mut self) -> Option<Chips> {
        *self.distributed_mut() = self.distributing();
        self.payouts()
            .iter()
            .filter(|p| p.strength() == &self.best())
            .filter(|p| p.pnl().risked() > self.distributed())
            .filter(|p| p.pnl().status() != State::Folding)
            .map(|p| p.pnl().risked())
            .min()
    }

    fn winnings(&self) -> Chips {
        self.payouts()
            .iter()
            .map(|p| p.pnl().risked())
            .map(|s| std::cmp::min(s, self.distributing()))
            .map(|s| (s - self.distributed()).max(0))
            .sum()
    }

    fn distribute(&mut self) {
        let chips = self.winnings();
        let best = self.best();
        let distributed = self.distributed();
        let mut winners = self
            .payouts_mut()
            .iter_mut()
            .filter(|p| p.pnl().status() != State::Folding)
            .filter(|p| p.strength() == &best)
            .filter(|p| p.pnl().risked() > distributed)
            .collect::<Vec<&mut Settlement>>();
        let n = Chips::try_from(winners.len()).expect("winners fit in Chips");
        let share = chips / n;
        let bonus = chips % n;
        for winner in &mut winners {
            winner.add(share);
        }
        for winner in winners
            .iter_mut()
            .take(usize::try_from(bonus).expect("non-negative remainder"))
        {
            winner.add(1);
        }
    }

    fn is_complete(&self) -> bool {
        let staked = self.payouts().iter().map(|p| p.pnl().risked()).sum::<Chips>();
        let reward = self.payouts().iter().map(|p| p.pnl().reward()).sum::<Chips>();
        staked == reward
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
            Settlement::from((50, State::Folding, Showdown::the_nuts())),
            Settlement::from((100, State::Betting, Showdown::two_pair())),
            Settlement::from((75, State::Folding, Showdown::the_nuts())),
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
            Settlement::from((50, State::Folding, Showdown::the_nuts())),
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
            Settlement::from((50, State::Shoving, Showdown::ace_high())),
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
            Settlement::from((50, State::Shoving, Showdown::the_nuts())),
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
            Settlement::from((50, State::Shoving, Showdown::two_pair())),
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
            Settlement::from((50, State::Shoving, Showdown::the_nuts())),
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
            Settlement::from((50, State::Folding, Showdown::the_nuts())),
            Settlement::from((100, State::Betting, Showdown::ace_high())),
            Settlement::from((75, State::Folding, Showdown::the_nuts())),
            Settlement::from((25, State::Folding, Showdown::the_nuts())),
        ])
        .settle();
        assert_eq!(settlement[0].pnl().reward(), 0);
        assert_eq!(settlement[1].pnl().reward(), 250);
        assert_eq!(settlement[2].pnl().reward(), 0);
        assert_eq!(settlement[3].pnl().reward(), 0);
    }
}
