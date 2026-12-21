use super::*;
use crate::RuleError;
use deuce::*;
use pokerkit::*;
use std::ops::Not;

/// Perfect-recall game history from a **single player's** perspective.
///
/// Where [`Game`] is memoryless, `Witness` tracks the complete action sequence from the start
/// of a hand. This is the inference-time type — hero knows their own cards but not the
/// opponent's; [`Perfect`] is the god's-view counterpart used for CFR traversal.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct Witness {
    pov: Turn,
    #[serde(default = "Witness::default_stacks")]
    stacks: [Chips; N],
    #[serde(default)]
    dealer: Position,
    actions: Vec<Action>,
    reveals: Arrangement,
}

impl Arbitrary for Witness {
    fn random() -> Self {
        Self::initial(Turn::Choice(0))
    }
}
impl Witness {
    /// Stacks at the start of the hand.
    #[must_use]
    pub fn stacks(&self) -> [Chips; N] {
        self.stacks
    }
    /// Dealer position for the hand.
    #[must_use]
    pub fn dealer(&self) -> Position {
        self.dealer
    }

    fn actions_mut(&mut self) -> &mut Vec<Action> {
        &mut self.actions
    }
}

impl Witness {
    /// Creates a recall at the start of a hand (blinds posted, no decisions).
    #[must_use]
    pub fn initial(pov: Turn) -> Self {
        Self {
            pov,
            stacks: [STACK; N],
            dealer: 0,
            actions: Vec::new(),
            reveals: Arrangement::from(Street::Pref),
        }
    }
    /// Creates a recall with explicit stacks and dealer (for live gameplay).
    #[must_use]
    pub fn initial_with(pov: Turn, reveals: Arrangement, stacks: [Chips; N], dealer: Position) -> Self {
        Self {
            pov,
            stacks,
            dealer,
            actions: Vec::new(),
            reveals,
        }
    }
    /// Returns a new recall with the given perspective.
    #[must_use]
    pub fn with_pov(&self, pov: Turn) -> Self {
        Self { pov, ..self.clone() }
    }
}

impl Recall for Witness {
    fn root(&self) -> Game {
        Game::blinds().into_iter().fold(self.base(), |mut g, a| g.consume(a))
    }

    fn actions(&self) -> &[Action] {
        &self.actions
    }
}

/// Strategy lookup methods.
impl Witness {
    /// Returns all betting edges (Open or Raise) available at the current state.
    #[must_use]
    pub fn betting_edges(&self) -> Vec<Edge> {
        let game = self.head();
        self.choices()
            .into_iter()
            .filter(|edge| matches!(edge, Edge::Open(_) | Edge::Raise(_)))
            .filter(|edge| matches!(game.actionize(*edge), Action::Raise(_)))
            .collect()
    }

    /// The uniform prior over villain holdings, as (observation, [`Perfect`]) pairs.
    ///
    /// Each villain observation shares hero's board but draws its pocket from
    /// cards not visible to hero; the [`Perfect`] carries both players' cards so
    /// downstream reach computation can look up the blueprint policy.
    #[must_use]
    pub fn possibilities(&self) -> Vec<(Observation, Perfect)> {
        self.seen()
            .opponents()
            .map(|villain| {
                let hole = Hole::from(*villain.pocket());
                (villain, Perfect::from((self, hole)))
            })
            .collect()
    }
}

/// Constructs recall from a POV and arrangement (no decisions yet).
/// Uses default stacks and dealer (analysis mode).
impl From<(Turn, Arrangement)> for Witness {
    fn from((pov, reveals): (Turn, Arrangement)) -> Self {
        Self {
            pov,
            stacks: [STACK; N],
            dealer: 0,
            actions: Vec::new(),
            reveals,
        }
    }
}

/// Random non-folding, on-grid actions from the root to the first decision on `street`, seen by
/// whoever acts there. A hand that ends or runs out before reaching it is redealt.
impl From<Street> for Witness {
    fn from(street: Street) -> Self {
        std::iter::repeat_with(|| Self::wander(street))
            .find_map(std::convert::identity)
            .expect("some deal reaches every street")
    }
}

/// Lossy: per-street card assignment uses canonical [`Hand`] iteration
/// order. Prefer constructing via [`Witness::try_arrange`] when an
/// [`Arrangement`] with the actual deal order is available.
impl From<(Turn, Observation, Vec<Action>)> for Witness {
    fn from((pov, seen, actions): (Turn, Observation, Vec<Action>)) -> Self {
        Self::try_build(pov, seen, actions).expect("valid action sequence")
    }
}

impl Witness {
    /// Fallible constructor from (POV, observation, actions), excluding blinds.
    ///
    /// **Lossy**: assigning public cards to street slots uses canonical [`Hand`]
    /// iteration order, and the original deal order is not recoverable from an
    /// [`Observation`] alone. Prefer [`try_arrange`](Self::try_arrange) when the
    /// caller has an [`Arrangement`] that preserves it.
    pub fn try_build(pov: Turn, seen: Observation, actions: Vec<Action>) -> Result<Self, RuleError> {
        Self::try_arrange(pov, Arrangement::from(seen), actions)
    }
    /// [`try_build`](Self::try_build) with explicit starting stacks.
    ///
    /// Depth-aware reconstruction: an off-100BB spot (e.g. a drifting
    /// elimination-tournament stack) replays its action sequence against the
    /// real stacks instead of the default 100BB, so the sequence stays legal
    /// and the resulting infoset keys at the correct depth.
    pub fn try_build_with(
        pov: Turn,
        seen: Observation,
        stacks: [Chips; N],
        actions: Vec<Action>,
    ) -> Result<Self, RuleError> {
        Self::try_arrange_with(pov, Arrangement::from(seen), stacks, actions)
    }
    /// Fallible constructor from (POV, arrangement, actions).
    ///
    /// `actions` must exclude blinds and draws — `sprout` auto-inserts the
    /// [`Draw`](Action::Draw)s at street boundaries from the arrangement.
    pub fn try_arrange(pov: Turn, reveals: Arrangement, actions: Vec<Action>) -> Result<Self, RuleError> {
        Self::try_arrange_with(pov, reveals, [STACK; N], actions)
    }
    /// [`try_arrange`](Self::try_arrange) with explicit starting stacks.
    pub fn try_arrange_with(
        pov: Turn,
        reveals: Arrangement,
        stacks: [Chips; N],
        actions: Vec<Action>,
    ) -> Result<Self, RuleError> {
        actions.into_iter().try_fold(
            Self {
                pov,
                stacks,
                dealer: 0,
                actions: Vec::new(),
                reveals,
            },
            |r, a| r.try_push(a),
        )
    }
}

impl Witness {
    fn wander(street: Street) -> Option<Self> {
        use rand::prelude::IndexedRandom;
        let mut witness = Self::from((Turn::Choice(0), Arrangement::from(Street::Rive)));
        loop {
            let head = witness.head();
            match head.turn() {
                Turn::Choice(actor) if head.street() == street => return Some(witness.with_pov(Turn::Choice(actor))),
                Turn::Choice(_) if head.street() < street => {
                    let edges = witness
                        .choices()
                        .into_iter()
                        .filter(|edge| !edge.is_folded())
                        .collect::<Vec<_>>();
                    let edge = *edges.choose(&mut rand::rng())?;
                    witness = witness.try_push(head.snap(head.actionize(edge))).ok()?;
                }
                _ => return None,
            }
        }
    }
}

/// State reconstruction methods.
impl Witness {
    /// Returns the initial game state (before blinds, with hero's hole cards).
    ///
    /// Every other seat is dealt off the cards hero cannot see.
    #[must_use]
    pub fn base(&self) -> Game {
        let mut deck = Hand::from(self.arr().deck());
        (0..N)
            .filter(|seat| Turn::Choice(*seat) != self.turn())
            .fold(Game::preblind(self.dealer(), self.stacks()).wipe(Hole::from(self.seen())), |game, seat| {
                game.deal(seat, Hole::from((deck.next().expect("deck"), deck.next().expect("deck"))))
            })
    }
    /// The current betting street.
    #[must_use]
    pub fn street(&self) -> Street {
        self.head().street()
    }
    /// The street based on Draw actions in the action sequence.
    pub fn drawn(&self) -> Street {
        Street::from(self.actions().iter().copied().filter(Action::is_chance).count() as isize)
    }
    /// The player perspective for this recall.
    #[must_use]
    pub fn turn(&self) -> Turn {
        self.pov
    }
    /// The card arrangement for this recall.
    #[must_use]
    pub fn arr(&self) -> Arrangement {
        self.reveals
    }
    /// The observation (hole cards + board) for this recall.
    #[must_use]
    pub fn seen(&self) -> Observation {
        self.arr().observation()
    }
    /// Resets to initial state (no decisions), preserving POV and cards.
    #[must_use]
    pub fn reset(&self) -> Self {
        Self {
            pov: self.turn(),
            stacks: self.stacks(),
            dealer: self.dealer(),
            reveals: self.arr(),
            actions: Vec::new(),
        }
    }
    /// Node index for graph traversal.
    #[must_use]
    pub fn cursor(&self) -> petgraph::graph::NodeIndex {
        petgraph::graph::NodeIndex::new(self.actions().len().saturating_sub(1))
    }
    /// Returns (position, action, street) for each action in the sequence.
    #[must_use]
    pub fn plays(&self) -> Vec<(Position, Action, Street)> {
        self.states()
            .windows(2)
            .zip(self.actions().iter().copied())
            .filter_map(|(pair, action)| {
                action
                    .is_choice()
                    .then(|| (pair[0].turn().position(), action, pair[0].street()))
            })
            .collect()
    }
    /// Finds the last aggressor on the final betting street.
    /// Returns None if no aggressive action was taken (all checks/calls).
    #[must_use]
    pub fn aggressor(&self) -> Option<Position> {
        self.plays()
            .into_iter()
            .filter_map(|(pos, action, _)| action.is_aggro().then_some(pos))
            .next_back()
    }
    /// Truncates actions to a specific street.
    #[must_use]
    pub fn truncate(&self, street: Street) -> Self {
        let pov = self.turn();
        let reveals = self.arr();
        let actions = self
            .states()
            .into_iter()
            .skip(1)
            .zip(self.actions().iter().copied())
            .map(|(game, action)| (action, game))
            .collect::<Vec<(Action, Game)>>()
            .into_iter()
            .take_while(|(_, game)| game.street() <= street)
            .map(|(action, _)| action)
            .collect::<Vec<Action>>();
        let recall = Self {
            pov,
            stacks: self.stacks(),
            dealer: self.dealer(),
            reveals,
            actions,
        };
        recall.sprout()
    }

    /// Swaps the card arrangement, updating draw actions to match.
    #[must_use]
    pub fn replace(&self, reveals: Arrangement) -> Self {
        let mut draws = reveals.draws();
        let actions = self
            .actions()
            .iter()
            .copied()
            .map(|old| if old.is_chance() { draws.next().unwrap_or(old) } else { old })
            .collect();
        Self {
            pov: self.turn(),
            stacks: self.stacks(),
            dealer: self.dealer(),
            actions,
            reveals,
        }
    }

    /// Player decisions (non-draw) for a specific street.
    #[must_use]
    pub fn decisions(&self, street: Street) -> Vec<Action> {
        let mut actions = Vec::new();
        let mut current = Street::Pref;
        for action in self.actions().iter().copied() {
            if action.is_chance() {
                current = current.next();
            } else if current == street {
                actions.push(action);
            }
        }
        actions
    }
    /// Returns all (Action, Edge, Street) tuples for choice nodes.
    #[must_use]
    pub fn yorrify(&self) -> Vec<(Action, Edge, Street)> {
        let mut current = Street::Pref;
        self.actions()
            .iter()
            .zip(self.history().iter())
            .filter_map(|(a, e)| {
                if a.is_chance() {
                    current = current.next();
                    None
                } else {
                    Some((*a, *e, current))
                }
            })
            .collect()
    }

    /// Community cards dealt so far (in deal order).
    #[must_use]
    pub fn board(&self) -> Vec<Card> {
        let street = self.head().street();
        Street::all()
            .iter()
            .skip(1)
            .filter(|s| **s <= street)
            .copied()
            .flat_map(|s| self.revealed(s))
            .collect()
    }

    /// Cards revealed on a specific street.
    #[must_use]
    pub fn revealed(&self, street: Street) -> Vec<Card> {
        self.arr().revealed(street)
    }
    /// The canonical form of the observation.
    #[must_use]
    pub fn isomorphism(&self) -> Isomorphism {
        Isomorphism::from(self.seen())
    }

    /// True if no decisions have been made.
    #[must_use]
    pub fn empty(&self) -> bool {
        self.actions().is_empty()
    }

    /// True if observation's public cards match the dealt draw actions.
    pub fn aligned(&self) -> bool {
        *self.seen().public()
            == self
                .actions()
                .iter()
                .copied()
                .filter_map(Action::hand)
                .fold(Hand::empty(), Hand::add)
    }
}

/// Game tree traversal, for UI components visualizing the decision structure.
impl Witness {
    /// Count of trailing aggressive edges on the current street, as of `history[0..i]`.
    fn aggression_at(&self, i: usize) -> usize {
        self.history()
            .iter()
            .copied()
            .take(i)
            .rev()
            .take_while(Edge::is_choice)
            .filter(Edge::is_aggro)
            .count()
    }
    /// Available edges at state index `i`; empty at terminal.
    fn edges_at(&self, i: usize) -> Vec<Edge> {
        self.states().get(i).map_or(Vec::new(), |game| match game.turn() {
            Turn::Chance => vec![Edge::Draw],
            Turn::Terminal => Vec::new(),
            Turn::Choice(_) => game.choices(self.aggression_at(i)).into_iter().collect(),
        })
    }
    /// Returns the edge taken at a specific state index, if any.
    fn taken_at(&self, i: usize) -> Option<Edge> {
        self.history().get(i).copied()
    }
    /// Per-state `(available_edges, index_of_taken_edge)` for visualization.
    #[must_use]
    pub fn tree_nodes(&self) -> Vec<(Vec<Edge>, Option<usize>)> {
        self.states()
            .into_iter()
            .enumerate()
            .map(|(i, _)| {
                let edges = self.edges_at(i);
                let taken = self.taken_at(i).and_then(|te| edges.iter().position(|e| *e == te));
                (edges, taken)
            })
            .collect()
    }
}

/// Action modification methods.
impl Witness {
    /// Removes the most recent action and any trailing draws.
    #[must_use]
    pub fn undo(&self) -> Self {
        debug_assert!(self.can_undo());
        let mut copy = self.clone();
        copy.actions_mut().pop();
        copy.recoil()
    }
    /// Adds an action, auto-inserting draw actions when needed.
    #[must_use]
    pub fn push(&self, action: Action) -> Self {
        self.try_push(action).expect("valid action")
    }
    /// Fallible version of [`push`](Self::push).
    pub fn try_push(&self, action: Action) -> Result<Self, RuleError> {
        if !self.can_push(&action) {
            return Err(RuleError::Illegal {
                action,
                turn: self.head().turn(),
            });
        }
        let mut copy = self.clone();
        copy.actions_mut().push(action);
        Ok(copy.sprout())
    }
}

/// Validation.
impl Witness {
    /// Validates alignment and playability, returning error if invalid.
    pub fn validate(self) -> Result<Self, RuleError> {
        let recall = self.sprout();
        if !recall.aligned() {
            return Err(RuleError::Misaligned(Box::new(self)));
        }
        if !recall.can_play() {
            return Err(RuleError::Unplayable(Box::new(self)));
        }
        Ok(recall)
    }

    /// Validates alignment for observation-only use (e.g. the opponent
    /// range), without requiring it to be the POV's turn. See `can_observe`.
    pub fn validate_observation(self) -> Result<Self, RuleError> {
        let recall = self.sprout();
        if !recall.aligned() {
            return Err(RuleError::Misaligned(Box::new(self)));
        }
        if !recall.can_observe() {
            return Err(RuleError::Inconsistent(Box::new(self)));
        }
        Ok(recall)
    }
}

/// Auto-advancement to non-chance states.
impl Witness {
    /// Advances by inserting draw actions until at a decision point.
    fn sprout(&self) -> Self {
        let mut copy = self.clone();
        while copy.can_deal() {
            let street = copy.head().street().next();
            let reveal = copy.revealed(street).into();
            copy.actions_mut().push(Action::Draw(reveal));
        }
        copy
    }

    /// Retreats by removing draw actions until at a decision point.
    fn recoil(&self) -> Self {
        let mut copy = self.clone();
        while copy.can_deal() {
            copy.actions_mut().pop();
        }
        copy
    }
}

/// State predicates.
impl Witness {
    /// True if it's hero's turn and observation is current.
    #[must_use]
    pub fn can_play(&self) -> bool {
        self.head().turn() == self.turn() //               is it our turn right now?
            && self.head().street() == self.seen().street() //    have we exhausted info from Obs?
    }

    /// True if the observation has enough cards to back every choice node in the action
    /// history. Independent of whose turn it is.
    ///
    /// The opponent range is a backward-looking function of past decisions (see
    /// `opponent_observations`), so it is well-defined at any node in the line where the
    /// observation covers the streets those decisions happened on — not just hero-to-act nodes.
    #[must_use]
    pub fn can_observe(&self) -> bool {
        let head = self.head();
        let seen = self.seen().street();
        head.street() == seen || (head.turn() == Turn::Chance && head.street() == seen.next())
    }

    /// True if the action is legal in the current state.
    #[must_use]
    pub fn can_push(&self, action: &Action) -> bool {
        self.head().is_allowed(action)
    }

    /// True if there are actions to undo.
    #[must_use]
    pub fn can_undo(&self) -> bool {
        !self.actions().is_empty()
    }

    /// True if a draw action should be auto-inserted.
    fn can_deal(&self) -> bool {
        self.can_know() && self.head().turn() == Turn::Chance
    }

    /// True if observation reveals more cards than current state.
    fn can_know(&self) -> bool {
        self.head().street() < self.seen().street()
    }
}

/// Compact table of the game history: cards in deal order, actions in a
/// fixed-width grid.
impl std::fmt::Display for Witness {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        const L: usize = 4;
        const R: usize = 44;
        const A: usize = 8;
        let hole = self
            .arr()
            .pocket()
            .iter()
            .map(|c| format!("{c}"))
            .collect::<Vec<_>>()
            .join(" ");
        let board = self
            .board()
            .iter()
            .map(|c| format!("{c}"))
            .collect::<Vec<_>>()
            .join(" ");
        let cards = if board.is_empty() { hole.clone() } else { format!("{hole} │ {board}") };
        writeln!(f, "┌{}┬{}┐", "─".repeat(L), "─".repeat(R))?;
        writeln!(f, "│ {:>2} │ {:<w$} │", self.turn().label(), cards, w = R - 2)?;
        writeln!(f, "├{}┼{}┤", "─".repeat(L), "─".repeat(R))?;
        Street::all()
            .iter()
            .filter_map(|street| {
                let actions = self.decisions(*street);
                actions.is_empty().not().then_some((street, actions))
            })
            .try_for_each(|(street, actions)| {
                let mut grid = String::new();
                for a in &actions {
                    use std::fmt::Write;
                    write!(grid, "{:<w$}", a.symbol(), w = A)?;
                }
                writeln!(f, "│ {:>2} │ {:<w$} │", street.symbol(), grid, w = R - 2)
            })?;
        write!(f, "└{}┴{}┘", "─".repeat(L), "─".repeat(R))
    }
}

impl Witness {
    fn default_stacks() -> [Chips; N] {
        [STACK; N]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ops::Not;

    /// initial recall: aligned, at preflop, empty (no decisions yet), reset is identity
    #[test]
    fn initial_invariants() {
        let r = Witness::initial(Turn::Choice(0));
        assert!(r.empty());
        assert!(r.aligned());
        assert_eq!(r.reset(), r);
        assert_eq!(r.seen().street(), Street::Pref);
        assert_eq!(r.head().street(), Street::Pref);
        assert_eq!(r.actions().len(), 0);
    }

    /// reset preserves pov and reveals, clears decisions back to just blinds
    /// reset is idempotent: reset(reset(x)) == reset(x)
    #[test]
    fn reset_idempotent() {
        let r = Witness::initial(Turn::Choice(0))
            .push(Action::Call(1))
            .push(Action::Raise(5))
            .push(Action::Raise(20))
            .push(Action::Call(15));
        assert_eq!(r.reset(), r.reset().reset());
    }

    /// push then undo returns to original path length
    #[test]
    fn push_undo_inverse() {
        let r = Witness::initial(Turn::Choice(0));
        let a = r.head().legal().first().copied().expect("legal");
        assert_eq!(r.push(a).undo().subgame().length(), r.subgame().length());
    }

    /// `base()` returns `Game::default` with hero's hole cards; no blinds posted yet `root()` returns
    /// game state after blinds are posted `head()` returns current state after applying all
    #[test]
    fn base_vs_root_vs_head() {
        let r = Witness::initial(Turn::Choice(0));
        let base = r.base();
        let root = r.root();
        let head = r.head();
        assert_eq!(base.street(), Street::Pref);
        assert_eq!(root.street(), Street::Pref);
        assert_eq!(head.street(), Street::Pref);
        assert_eq!(base.pot(), 0); // no blinds yet
        assert_eq!(root.pot(), Game::sblind() + Game::bblind()); // blinds posted
        assert_eq!(head.pot(), Game::sblind() + Game::bblind()); // same as root when empty
    }

    /// states reconstructs game states: [root, `after_action_0`, `after_action_1`, ..., head]
    /// states length = actions length + 1 (root state plus one state per action)
    #[test]
    fn states_reconstruction() {
        let r = Witness::initial(Turn::Choice(0)).push(Action::Call(1));
        let states = r.states();
        assert_eq!(states.len(), r.actions().len() + 1);
        assert_eq!(states.first(), Some(&r.root()));
        assert_eq!(states.last(), Some(&r.head()));
        states
            .windows(2)
            .zip(r.actions().iter())
            .for_each(|(pair, &act)| assert_eq!(pair[1], pair[0].apply(act)));
    }

    /// subgame returns current street edges only
    #[test]
    fn subgame_current_street() {
        let r = Witness::initial(Turn::Choice(0));
        assert_eq!(r.subgame().length(), 0);
        let r = r.push(Action::Call(1));
        assert_eq!(r.subgame().length(), 1);
    }

    /// aligned: observation street matches draws in actions
    /// From tuple uses `push()` which sprouts, so both approaches align
    #[test]
    fn alignment_check() {
        let obs = Observation::from(Street::Flop);
        let act = vec![
            Action::Call(1), //
            Action::Check,
        ];
        assert!(Witness::from((Turn::Choice(0), obs, act)).aligned());
        assert!(
            Witness::from((Turn::Choice(0), Arrangement::from(Street::Flop)))
                .push(Action::Call(1))
                .push(Action::Check)
                .aligned()
        );
    }

    /// behindness: `seen().street()` > `head().street()` means recall is behind
    /// this is valid when user sets observation before adding all actions
    #[test]
    fn behindness_observation_ahead() {
        let behind = Witness {
            pov: Turn::Choice(0),
            stacks: [STACK; N],
            dealer: 0,
            actions: Vec::new(),
            reveals: Arrangement::from(Street::Turn),
        };
        assert!(behind.seen().street() > behind.head().street()); // behind
        assert!(behind.aligned().not()); // not aligned until actions catch up
    }

    /// board length: pref=0, flop=3, turn=4, river=5
    #[test]
    fn board_by_street() {
        let r = Witness::from((Turn::Choice(0), Arrangement::from(Street::Rive)));
        assert_eq!(r.board().len(), 0);
        let r = r.push(Action::Call(1)).push(Action::Check);
        assert_eq!(r.board().len(), 3);
        let r = r.push(Action::Check).push(Action::Check);
        assert_eq!(r.board().len(), 4);
        let r = r.push(Action::Check).push(Action::Check);
        assert_eq!(r.board().len(), 5);
    }

    /// truncate cuts actions to specified street, then sprout advances if obs allows
    /// to test pure truncation, use observation matching target street
    #[test]
    fn truncate_to_street() {
        let r = Witness::from((Turn::Choice(0), Arrangement::from(Street::Flop)))
            .push(Action::Call(1)) // P0 pref
            .push(Action::Check) // P1 pref -> flop
            .push(Action::Check) // P1 flop
            .push(Action::Check); // P0 flop (no turn, obs is flop)
        let t = r.truncate(Street::Pref);
        // sprout advances to flop since obs has flop cards
        assert_eq!(r.head().street(), Street::Flop);
        assert_eq!(t.head().street(), Street::Flop);
        assert!(t.actions().len() < r.actions().len());
    }

    /// decisions(street) returns non-blind, non-draw actions for that street
    #[test]
    fn decisions_per_street() {
        let r = Witness::from((Turn::Choice(0), Arrangement::from(Street::Flop)))
            .push(Action::Call(1))
            .push(Action::Check)
            .push(Action::Check)
            .push(Action::Check);
        assert_eq!(r.decisions(Street::Pref).len(), 2);
        assert_eq!(r.decisions(Street::Flop).len(), 2);
        assert!(r.decisions(Street::Pref).iter().all(Action::is_choice));
        assert!(r.decisions(Street::Flop).iter().all(Action::is_choice));
    }

    /// walk through all streets: P0 first preflop, P1 first postflop
    #[test]
    fn playability_all_streets() {
        let r = Witness::from((Turn::Choice(0), Arrangement::from(Street::Rive)));
        assert_eq!(r.head().turn(), Turn::Choice(0));
        assert_eq!(r.head().street(), Street::Pref);
        let r = r.push(Action::Call(1)).push(Action::Check);
        assert_eq!(r.head().street(), Street::Flop);
        assert_eq!(r.head().turn(), Turn::Choice(1));
        let r = r.push(Action::Check).push(Action::Check);
        assert_eq!(r.head().street(), Street::Turn);
        assert_eq!(r.head().turn(), Turn::Choice(1));
        let r = r.push(Action::Check).push(Action::Check);
        assert_eq!(r.head().street(), Street::Rive);
        assert_eq!(r.head().turn(), Turn::Choice(1));
        assert!(r.aligned());
    }

    /// when not hero's turn, `head().turn()` != pov
    #[test]
    fn playability_not_our_turn() {
        let r = Witness::from((Turn::Choice(0), Arrangement::from(Street::Pref))).push(Action::Call(1));
        assert_eq!(r.head().turn(), Turn::Choice(1));
    }

    /// from Arrangement starts with empty actions (blinds in root)
    #[test]
    fn from_arrangement_empty_actions() {
        let r = Witness::from((Turn::Choice(0), Arrangement::from(Street::Pref)));
        assert_eq!(r.actions().len(), 0);
        // but root() has blinds posted
        assert_eq!(r.root().pot(), Game::sblind() + Game::bblind());
    }

    /// from tuple stores only provided actions (no blinds)
    #[test]
    fn from_tuple_stores_actions() {
        let obs = Observation::from(Street::Pref);
        let act = vec![
            Action::Call(1), //
        ];
        let r = Witness::from((Turn::Choice(0), obs, act.clone()));
        assert_eq!(r.actions().len(), act.len());
        // all_actions() includes blinds for display
        assert_eq!(r.complete().len(), Game::blinds().len() + act.len());
    }

    /// replace swaps arrangement, updates draw actions
    #[test]
    fn replace_swaps_arrangement() {
        let obs = Observation::from(Street::Flop);
        let act = vec![
            Action::Call(1), //
            Action::Check,
        ];
        let old = Witness::from((Turn::Choice(0), obs, act));
        let new = old.replace(Arrangement::from(Street::Flop));
        assert_ne!(new.seen(), old.seen());
        assert_eq!(new.turn(), old.turn());
    }

    /// revealed(street) returns cards for that street
    #[test]
    fn revealed_per_street() {
        let r = Witness::from((Turn::Choice(0), Arrangement::from(Street::Turn)));
        assert_eq!(r.revealed(Street::Flop).len(), 3);
        assert_eq!(r.revealed(Street::Turn).len(), 1);
        assert_eq!(r.revealed(Street::Rive).len(), 0);
    }

    /// empty: no decisions beyond blinds
    #[test]
    fn empty_means_no_decisions() {
        assert!(Witness::initial(Turn::Choice(0)).empty());
        assert!(Witness::initial(Turn::Choice(0)).push(Action::Call(1)).empty().not());
    }

    /// aggression counts trailing aggressive edges
    #[test]
    fn aggression_counts_trailing() {
        let obs = Observation::from(Street::Pref);
        let act = vec![
            Action::Raise(4), //
            Action::Raise(8),
        ];
        let r = Witness::from((Turn::Choice(0), obs, act));
        assert_eq!(
            r.aggression(),
            r.subgame()
                .into_iter()
                .rev()
                .take_while(Edge::is_choice)
                .filter(Edge::is_aggro)
                .count()
        );
    }

    /// choices returns nonempty abstracted edges
    #[test]
    fn choices_nonempty() {
        assert!(
            Witness::from((Turn::Choice(0), Arrangement::from(Street::Pref)))
                .choices()
                .length()
                > 0
        );
    }

    /// `can_play`: hero's turn and at observation street
    #[test]
    fn can_play_conditions() {
        let r = Witness::from((Turn::Choice(0), Arrangement::from(Street::Pref)));
        assert_eq!(r.can_play(), r.turn() == Turn::Choice(0)); // can_play iff pov matches head's turn
        let s = r.push(Action::Call(1));
        assert_eq!(s.can_play(), s.turn() == Turn::Choice(1)); // after P0 acts, it's P1's turn
    }

    /// `can_undo`: false at initial, true after push
    #[test]
    fn can_undo_conditions() {
        let r = Witness::initial(Turn::Choice(0));
        assert!(r.can_undo().not());
        assert!(r.push(Action::Call(1)).can_undo());
    }

    /// `can_push`: legal actions pass, illegal fail
    #[test]
    fn can_push_conditions() {
        let r = Witness::initial(Turn::Choice(0));
        assert!(r.can_push(&Action::Call(1)));
        assert!(r.can_push(&Action::Check).not());
    }
    /// `try_arrange` preserves the exact arrangement through street advances
    #[test]
    fn try_arrange_preserves_arrangement() {
        let arr = Arrangement::from(Street::Rive);
        let recall = Witness::try_arrange(
            Turn::Choice(0),
            arr,
            vec![Action::Call(1), Action::Check, Action::Check, Action::Check],
        )
        .unwrap();
        assert_eq!(recall.arr(), arr);
        assert_eq!(recall.revealed(Street::Flop), arr.revealed(Street::Flop));
        assert_eq!(recall.revealed(Street::Turn), arr.revealed(Street::Turn));
    }
    /// `try_build` and `try_arrange` agree when given the same observation
    #[test]
    fn try_build_matches_try_arrange_from_obs() {
        let obs = Observation::from(Street::Flop);
        let actions = vec![Action::Call(1), Action::Check];
        let from_build = Witness::try_build(Turn::Choice(0), obs, actions.clone()).unwrap();
        let from_arrange = Witness::try_arrange(Turn::Choice(0), Arrangement::from(obs), actions).unwrap();
        assert_eq!(from_build, from_arrange);
    }
    /// Draw actions inserted by sprout match the arrangement's revealed cards
    #[test]
    fn from_street_stops_at_the_first_decision_there() {
        Street::all().into_iter().for_each(|street| {
            let witness = Witness::from(street);
            assert_eq!(witness.head().street(), street);
            assert_eq!(witness.head().turn(), witness.turn());
            assert!(witness.actions().iter().all(|action| !matches!(action, Action::Fold)));
        });
    }
    #[test]
    fn sprout_draws_match_arrangement() {
        let arr = Arrangement::from(Street::Rive);
        let recall = Witness::try_arrange(Turn::Choice(0), arr, vec![Action::Call(1), Action::Check]).unwrap();
        let draws: Vec<Hand> = recall.actions().iter().copied().filter_map(Action::hand).collect();
        assert_eq!(draws.len(), 1);
        assert_eq!(draws[0], Hand::from(arr.revealed(Street::Flop)));
    }
    /// Every seat holds a distinct hand, and no seat holds a board card. Hero's pocket used to
    /// be dealt into all of them, which put the same card in two hands and on the felt twice.
    #[test]
    fn base_deals_every_seat_off_the_remaining_deck() {
        let arr = Arrangement::from(Street::Rive);
        let base = Witness::try_arrange(Turn::Choice(0), arr, vec![Action::Call(1), Action::Check])
            .unwrap()
            .base();
        let dealt = base
            .seats()
            .iter()
            .flat_map(|seat| Hand::from(seat.cards()))
            .chain(arr.public())
            .collect::<Vec<Card>>();
        assert_eq!(Hand::from(dealt.clone()).size() as usize, dealt.len(), "duplicate card across seats or board");
        assert_eq!(Hand::from(base.seats()[0].cards()), Hand::from(arr.pocket()), "hero keeps the pocket it was dealt");
    }
    /// `head` is re-derived on every read, so the opponent fill must not
    /// vary between two reads of the same witness.
    #[test]
    fn base_is_deterministic() {
        let recall =
            Witness::try_arrange(Turn::Choice(0), Arrangement::from(Street::Flop), vec![Action::Call(1)]).unwrap();
        assert_eq!(recall.base(), recall.base());
        assert_eq!(recall.head(), recall.head());
    }
}
