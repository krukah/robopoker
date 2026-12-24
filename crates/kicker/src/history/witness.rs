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
    pub fn stacks(&self) -> [Chips; N] {
        self.stacks
    }

    /// Dealer position for the hand.
    pub fn dealer(&self) -> Position {
        self.dealer
    }

    fn actions_mut(&mut self) -> &mut Vec<Action> {
        &mut self.actions
    }
}

impl Witness {
    /// Creates a recall at the start of a hand (blinds posted, no decisions).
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
                Turn::Choice(actor) if head.street() == street => {
                    return Some(witness.with_pov(Turn::Choice(actor)));
                }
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
    pub fn base(&self) -> Game {
        let mut deck = Hand::from(self.arr().deck());
        (0..N)
            .filter(|seat| Turn::Choice(*seat) != self.turn())
            .fold(Game::preblind(self.dealer(), self.stacks()).wipe(Hole::from(self.seen())), |game, seat| {
                game.deal(seat, Hole::from((deck.next().expect("deck"), deck.next().expect("deck"))))
            })
    }

    /// The current betting street.
    pub fn street(&self) -> Street {
        self.head().street()
    }

    /// The street based on Draw actions in the action sequence.
    pub fn drawn(&self) -> Street {
        Street::from(self.actions().iter().copied().filter(Action::is_chance).count() as isize)
    }

    /// The player perspective for this recall.
    pub fn turn(&self) -> Turn {
        self.pov
    }

    /// The card arrangement for this recall.
    pub fn arr(&self) -> Arrangement {
        self.reveals
    }

    /// The observation (hole cards + board) for this recall.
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
    pub fn cursor(&self) -> petgraph::graph::NodeIndex {
        petgraph::graph::NodeIndex::new(self.actions().len().saturating_sub(1))
    }

    /// Returns (position, action, street) for each action in the sequence.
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
    pub fn revealed(&self, street: Street) -> Vec<Card> {
        self.arr().revealed(street)
    }

    /// The canonical form of the observation.
    pub fn isomorphism(&self) -> Isomorphism {
        Isomorphism::from(self.seen())
    }

    /// True if no decisions have been made.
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
    pub fn can_observe(&self) -> bool {
        let head = self.head();
        let seen = self.seen().street();
        head.street() == seen || (head.turn() == Turn::Chance && head.street() == seen.next())
    }

    /// True if the action is legal in the current state.
    pub fn can_push(&self, action: &Action) -> bool {
        self.head().is_allowed(action)
    }

    /// True if there are actions to undo.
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
