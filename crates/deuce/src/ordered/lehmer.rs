use crate::*;

/// A compact encoding of card ordering within a [`Hand`].
///
/// Since `Hand` is an unordered bitset, deal-time card ordering is lost.
/// `Lehmer` records that ordering as a [Lehmer code](https://en.wikipedia.org/wiki/Lehmer_code)
/// packed into a single byte. This suffices for up to 5 cards (5! = 120 < 256).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Lehmer(u8);

impl Lehmer {
    /// The identity permutation (canonical ascending order).
    pub fn identity() -> Self {
        Self(0)
    }

    /// From an ordered slice of cards. Compares `Card` u8 encodings directly,
    /// no sort or intermediate allocation, since `Hand`'s iteration order
    /// matches that encoding.
    pub fn of(cards: &[Card]) -> Self {
        cards.iter().copied().collect()
    }

    /// Returns a zero-allocation [`CardSeq`] iterator that yields
    /// cards from `hand` in the order encoded by this permutation.
    pub fn arrange(&self, hand: Hand) -> CardSeq {
        let mut cards = [Card::from(0u8); 5];
        let mut n = 0u8;
        for card in hand {
            cards[n as usize] = card;
            n += 1;
        }
        CardSeq::new(cards, Self::decode(self.0, n), n)
    }

    /// Lehmer code from card ordering. Each position counts how many
    /// subsequent cards have a smaller u8 encoding (= lower canonical rank).
    fn encode(cards: [Card; 5], n: u8) -> u8 {
        let n = usize::from(n);
        (0..n)
            .map(|i| {
                cards[i + 1..n]
                    .iter()
                    .filter(|c| u8::from(**c) < u8::from(cards[i]))
                    .count() as u8
                    * Self::factorial(n - 1 - i)
            })
            .sum()
    }

    /// Decode Lehmer code to index permutation using a bitmask pool.
    /// The k-th available index is found by scanning set bits, replacing
    /// `Vec::remove` with O(1)-space bit manipulation.
    fn decode(mut code: u8, n: u8) -> [u8; 5] {
        let mut pool = (1u8 << n) - 1;
        let mut order = [0u8; 5];
        for (i, slot) in order.iter_mut().enumerate().take(n as usize) {
            let f = Self::factorial(n as usize - 1 - i);
            let bit = Self::nth_set_bit(pool, code / f);
            *slot = bit;
            pool ^= 1 << bit;
            code %= f;
        }
        order
    }

    /// Index of the k-th set bit in a bitmask.
    fn nth_set_bit(mask: u8, k: u8) -> u8 {
        (0..8u8).filter(|bit| mask & (1 << bit) != 0).nth(k as usize).unwrap()
    }

    pub(crate) fn factorial(n: usize) -> u8 {
        [1, 1, 2, 6, 24, 120][n]
    }
}

impl FromIterator<Card> for Lehmer {
    fn from_iter<I>(iter: I) -> Self
    where
        I: IntoIterator<Item = Card>,
    {
        let mut buf = [Card::from(0u8); 5];
        let mut n = 0u8;
        for card in iter {
            buf[n as usize] = card;
            n += 1;
        }
        debug_assert!(n <= 5);
        Self(Self::encode(buf, n))
    }
}

impl From<u8> for Lehmer {
    fn from(code: u8) -> Self {
        Self(code)
    }
}

impl From<Lehmer> for u8 {
    fn from(perm: Lehmer) -> Self {
        perm.0
    }
}

impl std::fmt::Display for Lehmer {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "σ{}", self.0)
    }
}
