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
        let n = winners.len();
        let share = chips / n as Chips;
        let bonus = chips % n as Chips;
        for winner in &mut winners {
            winner.add(share);
        }
        for winner in winners.iter_mut().take(bonus as usize) {
            winner.add(1);
        }
    }

    fn is_complete(&self) -> bool {
        let staked = self.payouts().iter().map(|p| p.pnl().risked()).sum::<Chips>();
        let reward = self.payouts().iter().map(|p| p.pnl().reward()).sum::<Chips>();
        staked == reward
    }
}
