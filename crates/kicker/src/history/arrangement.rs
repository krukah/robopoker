use super::*;
use deuce::*;
use pokerkit::*;
use rand::seq::IteratorRandom;

/// An ordered sequence of up to 7 cards as dealt.
///
/// Unlike [`Hand`] which is a set, `Arrangement` preserves dealing order:
/// the first two cards are the hole cards, followed by flop (3), turn (1),
/// and river (1). This is essential for UI display and card animation.
///
/// Empty slots are `None`, enabling witness deals (e.g., preflop-only).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub struct Arrangement([Option<Card>; 7]);

impl Default for Arrangement {
    fn default() -> Self {
        Self([
            Some(Card::try_from("2c").unwrap()),
            Some(Card::try_from("2d").unwrap()),
            None,
            None,
            None,
            None,
            None,
        ])
    }
}

impl Arrangement {
    /// Creates an arrangement with no cards.
    pub fn empty() -> Self {
        Self([None; 7])
    }

    /// Collects dealt cards into a vector.
    pub fn vec(&self) -> Vec<Card> {
        self.0.iter().filter_map(|&c| c).collect()
    }

    /// Number of dealt cards.
    pub fn len(&self) -> usize {
        self.0.iter().filter_map(|&c| c).count()
    }

    /// True iff no cards have been dealt.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Card at a specific index.
    pub fn get(&self, index: usize) -> Option<Card> {
        self.0.get(index).and_then(|&c| c)
    }

    /// True if the card is in this arrangement.
    pub fn contains(&self, card: &Card) -> bool {
        self.0.contains(&Some(*card))
    }

    /// Iterates over dealt cards.
    pub fn iter(&self) -> impl Iterator<Item = Card> + '_ {
        self.0.iter().filter_map(|&c| c)
    }

    /// Infers street from number of dealt cards.
    pub fn street(&self) -> Street {
        Street::from(self.len())
    }

    /// Converts to canonical form (normalized suits and order).
    #[must_use]
    pub fn normalize(&self) -> Self {
        Self::from(Observation::from(Isomorphism::from(Observation::from(*self))))
    }

    pub fn draws(&self) -> impl Iterator<Item = Action> + '_ {
        Street::all()
            .into_iter()
            .skip(1)
            .take_while(|s| *s <= self.street())
            .map(|s| Action::Draw(self.reveals(s).collect()))
    }

    /// Extends or truncates to the specified street.
    #[must_use]
    pub fn justify(&self, street: Street) -> Self {
        self.iter().chain(self.deck()).take(street.n_observed()).collect()
    }

    /// Cards revealed on a specific street.
    pub fn revealed(&self, street: Street) -> Vec<Card> {
        self.reveals(street).collect()
    }

    fn reveals(&self, street: Street) -> impl Iterator<Item = Card> + '_ {
        self.iter()
            .skip(street.n_observed() - street.n_revealed())
            .take(street.n_revealed())
    }

    /// Hole, flop, turn, river as sets; a street not yet dealt is empty.
    pub fn streets(&self) -> [Hand; 4] {
        Street::all().map(|street| self.reveals(street).collect())
    }

    /// Community cards (flop + turn + river).
    pub fn public(&self) -> Vec<Card> {
        self.iter().skip(Street::Pref.n_observed()).collect()
    }

    /// Hole cards (first two).
    pub fn pocket(&self) -> Vec<Card> {
        self.iter().take(Street::Pref.n_observed()).collect()
    }

    /// Remaining deck (cards not in arrangement).
    pub fn deck(&self) -> Deck {
        Deck::from(Hand::from(*self).complement())
    }

    /// Converts to an observation (set-based, order-independent).
    pub fn observation(&self) -> Observation {
        let pocket = self.iter().take(Street::Pref.n_observed()).collect::<Hand>();
        let public = self.iter().skip(Street::Pref.n_observed()).collect::<Hand>();
        assert!(
            matches!(self.len(), 2 | 5 | 6 | 7) && Hand::or(pocket, public).size() == self.len(),
            "valid observation from arrangement"
        );
        Observation::from((pocket, public))
    }

    /// Converts to canonical isomorphism.
    pub fn isomorphism(&self) -> Isomorphism {
        Isomorphism::from(self.observation())
    }

    /// Applies a random suit permutation and shuffles within positions.
    #[must_use]
    pub fn permute(self) -> Self {
        self.permute_by(&Permutation::random()).shuffle()
    }

    /// A representative of this isomorphism class drawn entirely from `deck` — the same hand,
    /// relabelled onto suits the table has not spoken for.
    ///
    /// The database answers with a canonical observation, and the suit labels on it are
    /// arbitrary: every one of the 24 relabellings is the same strategic hand.
    pub fn permute_within(self, deck: Deck) -> Option<Self> {
        Permutation::exhaust()
            .into_iter()
            .map(|perm| self.permute_by(&perm))
            .filter(|arr| arr.iter().all(|card| deck.contains(&card)))
            .choose(&mut rand::rng())
            .map(Self::shuffle)
    }

    /// Applies a specific suit permutation, preserving order.
    #[must_use]
    pub fn permute_by(&self, perm: &Permutation) -> Self {
        Self(self.0.map(|opt| {
            opt.map(|c| (c.rank(), c.suit()))
                .map(|(r, s)| Card::from((r, perm.map(&s))))
        }))
    }

    pub(super) fn shuffle(self) -> Self {
        std::iter::empty()
            .chain(self.observation().pocket().shuffle())
            .chain(self.observation().public().shuffle())
            .collect()
    }

    /// Applies suit canonicalization and re-sorts to maintain canonical order.
    #[must_use]
    pub fn normalize_suits(&self) -> Self {
        self.permute_by(&Permutation::from(&self.observation()))
    }

    /// [`Self::normalize_suits`], then each street sorted: suit names and order within a street
    /// carry no information, street order does. Suits interchangeable in the observation but
    /// split across streets can land two ways.
    #[must_use]
    pub fn canonical(&self) -> Self {
        let suited = self.normalize_suits();
        Street::all()
            .into_iter()
            .take_while(|street| *street <= suited.street())
            .flat_map(|street| suited.reveals(street).collect::<Hand>())
            .collect()
    }

    /// Applies only sorting canonicalization, preserving suits.
    #[must_use]
    pub fn normalize_sorts(&self) -> Self {
        Self::from(self.observation())
    }
}

impl Game {
    /// The acting seat's hole cards, then the board as dealt.
    pub fn arrangement(&self) -> Arrangement {
        Vec::<Card>::from(Hand::from(self.actor().cards()))
            .into_iter()
            .chain(self.board().cards())
            .collect()
    }
}

impl From<Arrangement> for Hand {
    fn from(cards: Arrangement) -> Hand {
        cards.iter().collect()
    }
}

impl From<Arrangement> for Vec<Card> {
    fn from(history: Arrangement) -> Self {
        history.vec()
    }
}

impl From<Arrangement> for Observation {
    fn from(history: Arrangement) -> Self {
        history.observation()
    }
}

impl From<Observation> for Arrangement {
    fn from(obs: Observation) -> Self {
        std::iter::empty().chain(*obs.pocket()).chain(*obs.public()).collect()
    }
}

impl From<Vec<Card>> for Arrangement {
    fn from(cards: Vec<Card>) -> Self {
        cards.into_iter().collect()
    }
}

/// In deal order. Cards past the river are dropped.
impl FromIterator<Card> for Arrangement {
    fn from_iter<I>(cards: I) -> Self
    where
        I: IntoIterator<Item = Card>,
    {
        let mut cards = cards.into_iter();
        Self(std::array::from_fn(|_| cards.next()))
    }
}

impl From<Street> for Arrangement {
    fn from(street: Street) -> Self {
        Self::from(Observation::from(street)).permute()
    }
}

impl pokerkit::Arbitrary for Arrangement {
    fn random() -> Self {
        Self::from(Observation::random()).permute()
    }
}

impl std::fmt::Display for Arrangement {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let cards = self
            .0
            .iter()
            .flatten()
            .map(Card::to_string)
            .collect::<Vec<_>>()
            .join(" ");
        write!(f, "{cards}")
    }
}
