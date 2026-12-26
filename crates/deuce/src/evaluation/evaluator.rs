use crate::*;

#[cfg(not(feature = "shortdeck"))]
const WHEEL: u16 = 0b_1000000001111;
#[cfg(not(feature = "shortdeck"))]
const LOWEST_STRAIGHT_RANK: Rank = Rank::Five;

#[cfg(feature = "shortdeck")]
const WHEEL: u16 = 0b_1000011110000;
#[cfg(feature = "shortdeck")]
const LOWEST_STRAIGHT_RANK: Rank = Rank::Nine;

/// Bitwise hand strength evaluator: given a [`Hand`] of 5-7 cards, searches
/// strongest (straight flush) to weakest (high card) and returns on first
/// match. No lookup tables — every detection is bit twiddling on the hand's
/// u64 representation. Arguably the fastest open-source implementation around.
#[derive(Clone, Copy)]
pub struct Evaluator(Hand);
impl From<Hand> for Evaluator {
    fn from(h: Hand) -> Self {
        Self(h)
    }
}

impl Evaluator {
    /// Best poker hand ranking, searched strongest-first.
    pub fn find_ranking(self) -> Ranking {
        None.or_else(|| self.find_straight_flush())
            .or_else(|| self.find_4_oak())
            .or_else(|| self.find_3_oak_2_oak())
            .or_else(|| self.find_flush())
            .or_else(|| self.find_straight())
            .or_else(|| self.find_3_oak())
            .or_else(|| self.find_2_oak_2_oak())
            .or_else(|| self.find_2_oak())
            .or_else(|| self.find_1_oak())
            .expect("at least one card in Hand")
    }

    /// Tie-breaking kickers: the highest unpaired cards outside the main
    /// ranking, as many as the hand type requires.
    pub fn find_kickers(self, value: Ranking) -> Kickers {
        match value.n_kickers() {
            0 => Kickers::from(0),
            n => Kickers::from(Self::highest(self.eligible(value), n)),
        }
    }

    /// Ranks that may serve as kickers for `value`, with its primary ranks
    /// already masked off.
    ///
    /// Every ranking draws from the whole hand except a flush, whose kickers
    /// have to come from the flush suit — drawing from the whole hand would let
    /// an off-suit card outrank a card that is actually in the flush.
    fn eligible(self, value: Ranking) -> u16 {
        value.mask()
            & match value {
                Ranking::Flush(_) => self.find_suit_of_flush().map_or(0, |suit| u16::from(self.0.of(&suit))),
                _ => u16::from(self.0),
            }
    }

    /// Keeps the `n` highest set bits, dropping the rest from the bottom.
    fn highest(mut bits: u16, n: usize) -> u16 {
        while n < bits.count_ones() as usize {
            bits &= !(1 << bits.trailing_zeros());
        }
        bits
    }

    fn find_1_oak(self) -> Option<Ranking> {
        self.find_rank_of_n_oak(1).map(Ranking::HighCard)
    }

    fn find_2_oak(self) -> Option<Ranking> {
        self.find_rank_of_n_oak(2).map(Ranking::OnePair) // unreachable
    }

    fn find_3_oak(self) -> Option<Ranking> {
        self.find_rank_of_n_oak(3).map(Ranking::ThreeOAK)
    }

    fn find_4_oak(self) -> Option<Ranking> {
        self.find_rank_of_n_oak(4).map(Ranking::FourOAK)
    }

    fn find_2_oak_2_oak(self) -> Option<Ranking> {
        self.find_rank_of_n_oak(2).and_then(|hi| {
            self.find_rank_of_n_oak_skip(2, Some(hi))
                .map(|lo| Ranking::TwoPair(hi, lo))
                .or(Some(Ranking::OnePair(hi))) // this makes OnePair unreachable
        })
    }

    fn find_3_oak_2_oak(self) -> Option<Ranking> {
        self.find_rank_of_n_oak(3).and_then(|triple| {
            self.find_rank_of_n_oak_skip(2, Some(triple))
                .map(|paired| Ranking::FullHouse(triple, paired))
        })
    }

    fn find_straight(self) -> Option<Ranking> {
        Self::find_rank_of_straight(self.0).map(Ranking::Straight)
    }

    fn find_flush(self) -> Option<Ranking> {
        self.find_suit_of_flush().map(|suit| {
            let bits = u16::from(self.0.of(&suit));
            let rank = Rank::from(bits);
            Ranking::Flush(rank)
        })
    }

    fn find_straight_flush(self) -> Option<Ranking> {
        self.find_suit_of_flush()
            .and_then(|suit| self.find_rank_of_straight_flush(suit).map(Ranking::StraightFlush))
    }

    fn find_rank_of_straight(hand: Hand) -> Option<Rank> {
        let wheel = WHEEL;
        let ranks = u16::from(hand);
        let mut bits = ranks;
        bits &= bits << 1;
        bits &= bits << 1;
        bits &= bits << 1;
        bits &= bits << 1;
        if bits > 0 {
            Some(Rank::from(bits))
        } else if wheel == (wheel & ranks) {
            Some(LOWEST_STRAIGHT_RANK)
        } else {
            None
        }
    }

    fn find_rank_of_straight_flush(self, suit: Suit) -> Option<Rank> {
        let hand = self.0.of(&suit);
        Self::find_rank_of_straight(hand)
    }

    fn find_suit_of_flush(self) -> Option<Suit> {
        Suit::all()
            .map(u64::from)
            .map(|u| u64::from(self.0) & u)
            .map(u64::count_ones)
            .iter()
            .position(|&n| n >= 5)
            .map(|i| Suit::from(i as u8))
    }

    fn find_rank_of_n_oak(self, n: usize) -> Option<Rank> {
        self.find_rank_of_n_oak_skip(n, None)
    }

    fn find_rank_of_n_oak_skip(self, n: usize, skip: Option<Rank>) -> Option<Rank> {
        let mut high = u64::from(Rank::Ace) << 4;
        while high > 0 {
            high >>= 4;
            if let Some(skip) = skip {
                let skip = u64::from(skip);
                let skip = high & skip;
                let skip = skip != 0;
                if skip {
                    continue;
                }
            }
            let mine = u64::from(self.0);
            let mine = high & mine;
            let mine = mine.count_ones() as usize >= n;
            if mine {
                return Some(Rank::lo(high));
            }
        }
        None
    }
}
