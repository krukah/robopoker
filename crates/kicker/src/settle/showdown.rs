use crate::*;
use deuce::*;
use pokerkit::Chips;

/// Computes chip distributions at showdown.
///
/// Handles side pots from all-ins, split pots between equal hands, and folded
/// players receiving nothing. Iterates by strength tier: take the strongest
/// unprocessed hand, compute the side pot that tier is eligible for, split it
/// among everyone at that strength, repeat until all chips are distributed.
pub struct Showdown<const P: usize> {
    payouts: [Settlement; P],
    distributing: Chips,
    distributed: Chips,
    best: Strength,
}

impl<const P: usize> From<[Settlement; P]> for Showdown<P> {
    fn from(payouts: [Settlement; P]) -> Self {
        Self {
            payouts,
            distributing: 0 as Chips,
            distributed: 0 as Chips,
            best: Strength::from((Ranking::MAX, Kickers::default())),
        }
    }
}

impl<const P: usize> Showdown<P> {
    fn payouts(&self) -> &[Settlement] {
        &self.payouts
    }

    fn payouts_mut(&mut self) -> &mut [Settlement] {
        &mut self.payouts
    }

    fn into_payouts(self) -> [Settlement; P] {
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
    pub fn settle(mut self) -> [Settlement; P] {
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
        let won = |p: &Settlement| {
            p.pnl().status() != State::Folding && p.strength() == &best && p.pnl().risked() > distributed
        };
        let count = self.payouts().iter().filter(|p| won(p)).count() as Chips;
        self.payouts_mut()
            .iter_mut()
            .filter(|p| won(p))
            .enumerate()
            .for_each(|(i, winner)| winner.add(chips / count + Chips::from((i as Chips) < chips % count)));
    }

    fn is_complete(&self) -> bool {
        let staked = self.payouts().iter().map(|p| p.pnl().risked()).sum::<Chips>();
        let reward = self.payouts().iter().map(|p| p.pnl().reward()).sum::<Chips>();
        staked == reward
    }
}
