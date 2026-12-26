//! Reference resolution: convert string refs in scenarios.json into the typed inputs
//! `Witness::try_build` requires.
//!
//! This is where the type-safety win lives — every parser used here is the canonical one from
//! the gameplay/cards crates, so a typo or invalid action sequence fails at this layer with a
//! real error, not silently as a SKIP later.
use super::*;

use deuce::*;
use kicker::*;

pub struct Catalog<'scenarios> {
    scenarios: &'scenarios Scenarios,
}

impl<'scenarios> Catalog<'scenarios> {
    pub fn new(scenarios: &'scenarios Scenarios) -> Self {
        Self { scenarios }
    }

    fn scenarios(&self) -> &'scenarios Scenarios {
        self.scenarios
    }

    pub fn hand(&self, name: &str) -> Result<&'scenarios HandDef, LitmusError> {
        self.scenarios().hands().get(name).ok_or(LitmusError::Hand)
    }

    pub fn history(&self, dotted: &str) -> Result<&'scenarios HistoryDef, LitmusError> {
        let (street, name) = dotted.split_once('.').ok_or(LitmusError::Dotted)?;
        self.scenarios()
            .histories()
            .get(street)
            .ok_or(LitmusError::Street)?
            .get(name)
            .ok_or(LitmusError::History)
    }

    pub fn category_default(&self, name: &str) -> Option<&'scenarios Expect> {
        self.scenarios()
            .categories()
            .get(name)
            .and_then(CategoryDef::default_expect)
    }
}

impl Catalog<'_> {
    /// Build a typed `Witness` from a hand-ref + history-ref pair.
    ///
    /// Fails on bad encoding, unknown ref, board/hole collision, illegal action
    /// sequence, or `expected_spr` mismatch against the SPR bucket the witness
    /// actually lands in.
    pub fn build_witness(catalog: &Catalog, hand_ref: &str, history_ref: &str) -> Result<Witness, LitmusError> {
        let hand = catalog.hand(hand_ref)?;
        let history = catalog.history(history_ref)?;
        let witness = Catalog::assemble(catalog, hand.cards(), history_ref, history.past().len())?;
        if let Some(claim) = history.expected_spr() {
            let want = match claim.to_ascii_lowercase().as_str() {
                "committed" => SPR::Committed,
                "low" => SPR::Low,
                "mid" => SPR::Mid,
                "deep" => SPR::Deep,
                _ => return Err(LitmusError::Claim),
            };
            let actual = witness.head().geometry();
            if actual != want {
                return Err(LitmusError::Spr { want, actual });
            }
        }
        Ok(witness)
    }

    /// The witness for raw hole cards after the first `n` actions of a history: the whole
    /// line when `n` is its length, a decision on the way to it when shorter. A witness sees
    /// only the board its own actions have dealt, so each street's cut of the board is tried
    /// and the one that leaves a decision on the street those actions reached is kept.
    pub fn assemble(catalog: &Catalog, cards: &str, history_ref: &str, n: usize) -> Result<Witness, LitmusError> {
        let board = Catalog::board(catalog, history_ref)?;
        let past = Catalog::actions(catalog, history_ref)?
            .into_iter()
            .take(n)
            .collect::<Vec<_>>();
        [0, 3, 4, 5]
            .into_iter()
            .filter(|&dealt| dealt <= board.len())
            .map(|dealt| Catalog::deal(catalog, cards, &board[..dealt], history_ref, past.clone()))
            .find(|built| {
                built
                    .as_ref()
                    .is_ok_and(|w| w.head().turn() != Turn::Chance && w.head().street() == w.seen().street())
            })
            .unwrap_or_else(|| {
                Catalog::deal(catalog, cards, &board, history_ref, past.clone()).and(Err(LitmusError::Unreached(n)))
            })
    }

    /// The board cards a history's template names, in order.
    fn board(catalog: &Catalog, history_ref: &str) -> Result<Vec<String>, LitmusError> {
        Ok(catalog
            .history(history_ref)?
            .seen_template()
            .and_then(|t| t.split('~').nth(1))
            .unwrap_or_default()
            .split_whitespace()
            .map(str::to_string)
            .collect())
    }

    fn deal(
        catalog: &Catalog,
        cards: &str,
        board: &[String],
        history_ref: &str,
        past: Vec<Action>,
    ) -> Result<Witness, LitmusError> {
        let history = catalog.history(history_ref)?;
        let seen = match board {
            [] => cards.to_string(),
            board => format!("{cards} ~ {}", board.join(" ")),
        };
        let turn = Turn::try_from(history.turn())?;
        let obs = Observation::try_from(seen.as_str()).map_err(|_| LitmusError::Observation)?;
        match history.stacks() {
            None => Ok(Witness::try_build(turn, obs, past)?),
            Some(stacks) => {
                // Scenarios are heads-up; widen into the N-seat array so the lib
                // compiles at any table size (extra seats sit empty).
                let mut seats = [0; pokerkit::N];
                seats.iter_mut().zip(stacks).for_each(|(seat, stack)| *seat = stack);
                Ok(past
                    .into_iter()
                    .try_fold(Witness::initial_with(turn, Arrangement::from(obs), seats, 0), |w, a| w.try_push(a))?)
            }
        }
    }

    /// A history's voluntary actions, parsed.
    pub fn actions(catalog: &Catalog, history_ref: &str) -> Result<Vec<Action>, LitmusError> {
        catalog
            .history(history_ref)?
            .past()
            .iter()
            .map(|s| Action::try_from(s.as_str()).map_err(|_| LitmusError::Action))
            .collect()
    }

    /// Every two-card holding the history's board leaves, as `AcKd`-style strings.
    pub fn combos(catalog: &Catalog, history_ref: &str) -> Result<Vec<String>, LitmusError> {
        let board = Catalog::board(catalog, history_ref)?;
        let deck = "23456789TJQKA"
            .chars()
            .flat_map(|r| "cdhs".chars().map(move |s| format!("{r}{s}")))
            .filter(|card| !board.contains(card))
            .collect::<Vec<String>>();
        Ok(deck
            .iter()
            .enumerate()
            .flat_map(|(i, a)| deck.iter().skip(i + 1).map(move |b| format!("{a}{b}")))
            .collect())
    }

    pub fn parse_edge(s: &str) -> Result<Edge, LitmusError> {
        Ok(Edge::try_from(s)?)
    }
}
