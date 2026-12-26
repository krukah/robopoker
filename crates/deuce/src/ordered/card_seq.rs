use crate::*;

/// Zero-allocation iterator yielding cards in permuted order.
///
/// Produced by [`Lehmer::arrange`] or [`HandSeq::cards`]. Holds a stack-allocated snapshot of
/// the canonical cards and the decoded index permutation.
///
/// [`HandSeq::cards`]: crate::HandSeq::cards
/// [`Lehmer::arrange`]: crate::Lehmer::arrange
#[derive(Debug, Clone, Copy)]
pub struct CardSeq {
    cards: [Card; 5],
    order: [u8; 5],
    index: u8,
    count: u8,
}

impl CardSeq {
    pub(crate) fn new(cards: [Card; 5], order: [u8; 5], count: u8) -> Self {
        Self {
            cards,
            order,
            index: 0,
            count,
        }
    }

    fn cards(&self) -> &[Card; 5] {
        &self.cards
    }

    fn order(&self) -> &[u8; 5] {
        &self.order
    }

    fn index(&self) -> u8 {
        self.index
    }

    fn index_mut(&mut self) -> &mut u8 {
        &mut self.index
    }

    fn end(&self) -> u8 {
        self.count
    }

    fn end_mut(&mut self) -> &mut u8 {
        &mut self.count
    }

    fn card(&self, i: u8) -> Card {
        self.cards()[self.order()[i as usize] as usize]
    }
}

#[allow(
    clippy::copy_iterator,
    reason = "CardSeq is a small value cursor; a copy restarts from the same position by design"
)]
impl Iterator for CardSeq {
    type Item = Card;

    fn next(&mut self) -> Option<Card> {
        (self.index() < self.end()).then(|| {
            let card = self.card(self.index());
            *self.index_mut() += 1;
            card
        })
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = (self.end() - self.index()) as usize;
        (n, Some(n))
    }
}

impl DoubleEndedIterator for CardSeq {
    fn next_back(&mut self) -> Option<Card> {
        (self.index() < self.end()).then(|| {
            *self.end_mut() -= 1;
            self.card(self.end())
        })
    }
}

impl ExactSizeIterator for CardSeq {}
impl std::iter::FusedIterator for CardSeq {}

impl FromIterator<CardSeq> for Hand {
    fn from_iter<I>(iter: I) -> Self
    where
        I: IntoIterator<Item = CardSeq>,
    {
        iter.into_iter().flatten().collect()
    }
}
