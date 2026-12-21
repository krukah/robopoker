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
    #[must_use]
    pub fn new(scenarios: &'scenarios Scenarios) -> Self {
        Self { scenarios }
    }

    fn scenarios(&self) -> &'scenarios Scenarios {
        self.scenarios
    }

    pub fn hand(&self, name: &str) -> Result<&'scenarios HandDef, LitmusError> {
        self.scenarios()
            .hands()
            .get(name)
            .ok_or_else(|| LitmusError::UnknownHand(name.to_string()))
    }

    pub fn history(&self, dotted: &str) -> Result<&'scenarios HistoryDef, LitmusError> {
        let (street, name) = dotted
            .split_once('.')
            .ok_or_else(|| LitmusError::HistoryRef(dotted.to_string()))?;
        self.scenarios()
            .histories()
            .get(street)
            .ok_or_else(|| LitmusError::UnknownStreet(dotted.to_string()))?
            .get(name)
            .ok_or_else(|| LitmusError::UnknownHistory(dotted.to_string()))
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
        let seen = match history.seen_template() {
            None => hand.cards().to_string(),
            Some(tmpl) => tmpl.replacen('*', hand.cards(), 1),
        };
        let turn = Turn::try_from(history.turn()).map_err(LitmusError::Turn)?;
        let obs = Observation::try_from(seen.as_str()).map_err(LitmusError::Observation)?;
        let past = history
            .past()
            .iter()
            .map(|s| Action::try_from(s.as_str()).map_err(LitmusError::Action))
            .collect::<Result<Vec<_>, LitmusError>>()?;
        let witness = match history.stacks() {
            None => Witness::try_build(turn, obs, past),
            Some(stacks) => {
                // Scenarios are heads-up; widen into the N-seat array so the lib
                // compiles at any table size (extra seats sit empty).
                let mut seats = [0; pokerkit::N];
                seats.iter_mut().zip(stacks).for_each(|(seat, stack)| *seat = stack);
                past.into_iter()
                    .try_fold(Witness::initial_with(turn, Arrangement::from(obs), seats, 0), |w, a| w.try_push(a))
            }
        }
        .map_err(LitmusError::Witness)?;
        if let Some(claim) = history.expected_spr() {
            let claim = SPR::try_from(claim.as_str()).map_err(LitmusError::Spr)?;
            let actual = witness.head().geometry();
            if actual != claim {
                return Err(LitmusError::SprMismatch {
                    witness: Box::new(witness),
                    claim,
                    actual,
                });
            }
        }
        Ok(witness)
    }

    pub fn parse_edge(s: &str) -> Result<Edge, LitmusError> {
        Edge::try_from(s).map_err(LitmusError::Edge)
    }
}
