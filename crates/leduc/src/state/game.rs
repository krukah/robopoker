use crate::*;

/// Position within a betting round, named by the round's actions so far.
///
/// A round allows two bets: a bet, then one raise. Player 0 acts first,
/// so the spots alternate actors and a raise caps the round.
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub enum Spot {
    Open,
    Check,
    Bet,
    CheckBet,
    BetRaise,
    CheckBetRaise,
}

impl Spot {
    /// Bets made this round: none, a bet, or a bet and its raise.
    pub fn bets(&self) -> u8 {
        match self {
            Spot::Open | Spot::Check => 0,
            Spot::Bet | Spot::CheckBet => 1,
            Spot::BetRaise | Spot::CheckBetRaise => 2,
        }
    }

    pub(crate) fn actor(self) -> usize {
        match self {
            Spot::Open | Spot::CheckBet | Spot::BetRaise => 0,
            Spot::Check | Spot::Bet | Spot::CheckBetRaise => 1,
        }
    }

    /// Check or bet with no bet to face, fold, call or raise facing a bet, fold or call facing a raise.
    pub fn menu(&self) -> &'static [LeducEdge] {
        match self.bets() {
            0 => &[LeducEdge::Check, LeducEdge::Raise],
            1 => &[LeducEdge::Fold, LeducEdge::Call, LeducEdge::Raise],
            _ => &[LeducEdge::Fold, LeducEdge::Call],
        }
    }

    /// The spot after the actor bets or raises.
    pub(crate) fn raise(self) -> Self {
        match self {
            Spot::Open => Spot::Bet,
            Spot::Check => Spot::CheckBet,
            Spot::Bet => Spot::BetRaise,
            Spot::CheckBet => Spot::CheckBetRaise,
            Spot::BetRaise | Spot::CheckBetRaise => unreachable!("two bets cap a round"),
        }
    }

    /// The round's actions that led here.
    pub fn history(&self) -> &'static [LeducEdge] {
        match self {
            Spot::Open => &[],
            Spot::Check => &[LeducEdge::Check],
            Spot::Bet => &[LeducEdge::Raise],
            Spot::CheckBet => &[LeducEdge::Check, LeducEdge::Raise],
            Spot::BetRaise => &[LeducEdge::Raise, LeducEdge::Raise],
            Spot::CheckBetRaise => &[LeducEdge::Check, LeducEdge::Raise, LeducEdge::Raise],
        }
    }

    /// The action that closes a round from here without a fold, if one does.
    pub fn closer(&self) -> Option<LeducEdge> {
        match self {
            Spot::Open => None,
            Spot::Check => Some(LeducEdge::Check),
            _ => Some(LeducEdge::Call),
        }
    }
}
