use deuce::*;
use kicker::*;
use pokerkit::*;
use std::ops::AddAssign;

/// Street-specific histogram sizes derived from clustering parameters.
/// Each value is `Street::n_abstractions()` for that street.
pub const N_PREF: usize = Street::Pref.n_abstractions();
pub const N_FLOP: usize = Street::Flop.n_abstractions();
pub const N_TURN: usize = Street::Turn.n_abstractions();
pub const N_RIVE: usize = Street::Rive.n_abstractions();

/// Type aliases for street-specific bin arrays.
pub type BinsPref = Bins<N_PREF>;
pub type BinsFlop = Bins<N_FLOP>;
pub type BinsTurn = Bins<N_TURN>;
pub type BinsRive = Bins<N_RIVE>;

/// A zero-allocation distribution over abstraction buckets: dense counts
/// indexed by [`Abstraction::index`], plus a running `weight` so density is a
/// single divide. `N` is the street's abstraction count, fixed at compile time
/// so every `Bins` is stack-allocated at exactly its street's size.
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct Bins<const N: usize> {
    /// The street these bins represent.
    street: Street,
    /// Total count across all bins (normalization denominator).
    weight: usize,
    /// Dense array of counts indexed by abstraction index.
    counts: [usize; N],
}

impl<const N: usize> Bins<N> {
    /// Creates an empty bin array for the given street.
    #[must_use]
    pub const fn new(street: Street) -> Self {
        Self {
            street,
            weight: 0,
            counts: [0; N],
        }
    }
    fn weight(&self) -> usize {
        self.weight
    }

    fn weight_mut(&mut self) -> &mut usize {
        &mut self.weight
    }

    fn tally(&self) -> &[usize; N] {
        &self.counts
    }

    fn tally_mut(&mut self) -> &mut [usize; N] {
        &mut self.counts
    }

    /// Sets the count for a specific abstraction.
    #[allow(unsafe_code)]
    pub fn set(&mut self, abs: Abstraction, count: usize) {
        // SAFETY: an Abstraction of this street indexes one of its N buckets, so abs.index() < N.
        unsafe { *self.tally_mut().get_unchecked_mut(abs.index()) = count }
        *self.weight_mut() += count;
    }
    /// Number of non-zero bins (support size).
    #[must_use]
    pub fn n(&self) -> usize {
        self.tally().iter().filter(|&&c| c > 0).count()
    }
    /// Probability mass at a specific abstraction.
    #[allow(unsafe_code)]
    #[must_use]
    pub fn density(&self, x: &Abstraction) -> Probability {
        // SAFETY: an Abstraction of this street indexes one of its N buckets, so x.index() < N.
        Numeric::count(unsafe { *self.tally().get_unchecked(x.index()) }) / Numeric::count(self.weight())
    }
    /// Iterates over (index, count) pairs.
    pub fn counts(&self) -> impl Iterator<Item = (usize, &usize)> + '_ {
        self.tally().iter().enumerate()
    }
    /// The street these bins represent.
    #[must_use]
    pub fn street(&self) -> Street {
        self.street
    }
    /// Increments the count for an abstraction by 1.
    #[allow(unsafe_code)]
    pub fn increment(&mut self, abs: Abstraction) {
        self.weight_mut().add_assign(1usize);
        // SAFETY: an Abstraction of this street indexes one of its N buckets, so abs.index() < N.
        unsafe { self.tally_mut().get_unchecked_mut(abs.index()).add_assign(1usize) }
    }
    /// Merges another bin array into this one.
    pub fn merge<const M: usize>(&mut self, other: &Bins<M>) {
        debug_assert_eq!(N, M);
        *self.weight_mut() += other.weight();
        self.tally_mut()
            .iter_mut()
            .zip(other.tally())
            .for_each(|(a, b)| a.add_assign(b));
    }
    /// Iterates over abstractions with non-zero counts.
    pub fn support(&self) -> impl Iterator<Item = Abstraction> + '_ {
        self.counts()
            .filter(|&(_, &count)| count > 0)
            .map(|(i, _)| Abstraction::from((self.street(), i)))
    }
    /// First abstraction in the support (for type inference).
    #[must_use]
    pub fn peek(&self) -> Abstraction {
        self.support().next().expect("non empty histogram")
    }
    /// Expected equity. Only valid on River, over Equity abstractions.
    #[must_use]
    pub fn equity(&self) -> Probability {
        debug_assert!(matches!(self.street(), Street::Rive));
        debug_assert!(matches!(self.peek().street(), Street::Rive));
        self.pdf().iter().map(|(x, y)| x * y).sum()
    }
    /// (equity, probability) pairs, the equity abstraction converted to its
    /// `[0,1]` value.
    #[must_use]
    pub fn pdf(&self) -> Vec<(Probability, Probability)> {
        debug_assert!(matches!(self.street(), Street::Rive));
        debug_assert!(matches!(self.peek().street(), Street::Rive));
        self.counts()
            .filter(|(_, c)| c > &&0)
            .map(|(i, &count)| (Abstraction::from((self.street(), i)), Numeric::count(count)))
            .map(|(a, b)| (a, b / Numeric::count(self.weight())))
            .map(|(k, v)| (Probability::from(k), Probability::from(v)))
            .collect()
    }
    /// (abstraction, density) pairs, densest first.
    #[must_use]
    pub fn distribution(&self) -> Vec<(Abstraction, Probability)> {
        let mut distribution = self.support().map(|abs| (abs, self.density(&abs))).collect::<Vec<_>>();
        distribution.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        distribution
    }
}
