use super::*;
use deuce::*;
use kicker::*;
use mccfr::*;

/// One board, small enough that suites can bucket every hand on it.
pub struct Runout;

impl Runout {
    pub const TURN: &'static str = "8c5dTc2h";
    const BUCKETS: usize = 32;

    /// A blueprint that knows nothing. It buckets hands, street by street and on every river, by
    /// how many others they beat there, and knows of no other board.
    pub fn blueprint() -> &'static Flagship {
        static BLUEPRINT: std::sync::LazyLock<Flagship> = std::sync::LazyLock::new(|| {
            Flagship::new(
                Book::default(),
                NlheEncoder(
                    [0, 3, 4]
                        .into_iter()
                        .map(Runout::board)
                        .chain(
                            HandIterator::from((1, Runout::board(4))).map(|river| Hand::add(river, Runout::board(4))),
                        )
                        .flat_map(Runout::ranked)
                        .collect(),
                    std::marker::PhantomData,
                ),
            )
        });
        &BLUEPRINT
    }

    /// Random hands, and a random river.
    pub fn deal<R>(rng: &mut R) -> Dealt
    where
        R: rand::Rng + ?Sized,
    {
        let mut deck = Deck::from(Self::board(4).complement());
        let holes = std::array::from_fn(|_| deck.hole(rng));
        let river = deck.draw(rng);
        let cards = Self::cards();
        Dealt::new(holes, std::array::from_fn(|nth| cards.get(nth).copied().unwrap_or(river)))
    }

    fn cards() -> Vec<Card> {
        Card::parse(Self::TURN).expect("cards")
    }

    fn board(dealt: usize) -> Hand {
        Self::cards().into_iter().take(dealt).collect()
    }

    fn ranked(board: Hand) -> impl Iterator<Item = (Isomorphism, Abstraction)> {
        let mut hands = HandIterator::from((2, board)).collect::<Vec<_>>();
        hands.sort_by_key(|hand| Strength::from(Hand::add(*hand, board)));
        let count = hands.len();
        hands
            .into_iter()
            .map(move |hand| Observation::from((hand, board)))
            .enumerate()
            .map(move |(rank, seen)| {
                (Isomorphism::from(seen), Abstraction::from((seen.street(), rank * Self::BUCKETS / count)))
            })
    }
}
