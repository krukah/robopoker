use super::*;
use deuce::*;
use pokerkit::*;

/// Every card of one hand, dealt before any of it is played. Each seat has the default stack, and
/// the first is on the button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dealt {
    holes: [Hole; N],
    board: [Card; 5],
}

impl Dealt {
    pub fn new(holes: [Hole; N], board: [Card; 5]) -> Self {
        Self { holes, board }
    }

    pub fn random<R>(rng: &mut R) -> Self
    where
        R: rand::Rng + ?Sized,
    {
        let mut deck = Deck::new();
        Self::new(std::array::from_fn(|_| deck.hole(rng)), std::array::from_fn(|_| deck.draw(rng)))
    }

    /// The hand after the players' actions in `line`, as it really stands. An all-in runs out.
    pub fn game(&self, line: &[Action]) -> Result<Game, PlayError> {
        let head = self.seen(0, Street::Rive, line)?.head();
        Ok(self
            .holes()
            .into_iter()
            .enumerate()
            .fold(head, |game, (seat, hole)| game.deal(seat, hole)))
    }

    /// The hand after `line`, as `seat` knows it.
    pub fn witness(&self, seat: Position, line: &[Action]) -> Result<Witness, PlayError> {
        self.seen(seat, self.game(line)?.street(), line)
    }

    fn holes(&self) -> [Hole; N] {
        self.holes
    }

    fn board(&self) -> [Card; 5] {
        self.board
    }

    fn seen(&self, seat: Position, street: Street, line: &[Action]) -> Result<Witness, PlayError> {
        Witness::try_arrange(
            Turn::Choice(seat),
            Vec::<Card>::from(Hand::from(self.holes()[seat]))
                .into_iter()
                .chain(self.board())
                .take(street.n_observed())
                .collect(),
            line.to_vec(),
        )
    }
}
