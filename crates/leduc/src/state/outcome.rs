use crate::*;
use mccfr::units::*;

/// Terminal outcome of a Leduc hand: a fold at a round's spot, or a showdown after both rounds closed.
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Outcome {
    FoldR1(Spot),
    FoldR2(Card, Spot, Spot),
    Showdown(Card, Spot, Spot),
}

impl Outcome {
    /// Chips each player put in: an ante of one, then bets of two and four.
    fn pot(self) -> [u8; 2] {
        match self {
            Outcome::FoldR1(r1) => Self::folded(1, 2, r1),
            Outcome::FoldR2(_, r1, r2) => Self::folded(1 + 2 * r1.bets(), 4, r2),
            Outcome::Showdown(_, r1, r2) => [1 + 2 * r1.bets() + 4 * r2.bets(); 2],
        }
    }

    /// Whoever folds at `spot` is one bet of `size` behind its opponent.
    fn folded(base: u8, size: u8, spot: Spot) -> [u8; 2] {
        let mut pot = [base + size * spot.bets(); 2];
        pot[spot.actor()] -= size;
        pot
    }

    pub(crate) fn payoff(self, p: usize, hole: [Card; 2]) -> Utility {
        let pot = self.pot();
        match self {
            Outcome::FoldR1(spot) | Outcome::FoldR2(_, _, spot) if spot.actor() == p => -Utility::from(pot[p]),
            Outcome::FoldR1(spot) | Outcome::FoldR2(_, _, spot) => Utility::from(pot[spot.actor()]),
            Outcome::Showdown(board, _, _) => {
                let rank = board.rank();
                let r0 = hole[0].rank();
                let r1 = hole[1].rank();
                let pair0 = r0 == rank;
                let pair1 = r1 == rank;
                let winner = match (pair0, pair1) {
                    (true, false) => Some(0usize),
                    (false, true) => Some(1usize),
                    _ => match r0.cmp(&r1) {
                        std::cmp::Ordering::Greater => Some(0),
                        std::cmp::Ordering::Less => Some(1),
                        std::cmp::Ordering::Equal => None,
                    },
                };
                match winner {
                    None => 0.0,
                    Some(w) if w == p => Utility::from(pot[1 - p]),
                    Some(_) => -Utility::from(pot[p]),
                }
            }
        }
    }
}
