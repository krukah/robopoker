use super::*;
use deuce::*;
use pokerkit::*;
use std::ops::Not;

/// The memoryless state machine for a No-Limit Hold'em hand.
///
/// Deliberately memoryless: only the current state, not the history that reached
/// it, so the same CFR node can be arrived at via different action sequences.
/// Transitions are functional — [`apply`](Self::apply) returns a new `GameN`, so
/// tree traversal needs no undo logic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GameN<const P: usize> {
    pot: Chips,
    board: Board,
    seats: [Seat; P],
    dealer: Position,
    ticker: Position,
}

/// Heads-up game (the default configuration).
pub type Game = GameN<{ N }>;
/// Two-player game.
pub type HeadsUp = GameN<2>;
/// Six-player game.
pub type FunTable = GameN<6>;
/// Ten-player game.
pub type NitTable = GameN<10>;

impl<const P: usize> Default for GameN<P> {
    fn default() -> Self {
        Self::preblind(0, [STACK; P])
    }
}

/// Game tree entry points.
impl<const P: usize> GameN<P> {
    /// Deals random hole cards to each player but does NOT post blinds.
    pub fn preblind(dealer: Position, stacks: [Chips; P]) -> Self {
        let ref mut rng = rand::rng();
        let mut deck = Deck::new();
        Self {
            pot: 0,
            board: Board::empty(),
            seats: std::array::from_fn(|i| Seat::from((deck.hole(rng), stacks[i]))),
            dealer,
            ticker: usize::from(P != 2),
        }
    }

    /// Canonical MCCFR root: blinds posted, 100bb stacks, P0 on the button.
    pub fn root() -> Self {
        let mut game = Self::default();
        game.act(game.posts());
        game.act(game.posts());
        game
    }

    /// Creates a game with custom dealer and stacks, posts blinds.
    pub fn from_start(dealer: Position, stacks: [Chips; P]) -> Self {
        let mut game = Self::preblind(dealer, stacks);
        game.act(game.posts());
        game.act(game.posts());
        game
    }

    /// Sets a specific seat's hole cards.
    #[must_use]
    pub fn deal(mut self, position: Position, hole: Hole) -> Self {
        self.seats_mut()[position].reset_cards(hole);
        self
    }

    /// Replaces all players' hole cards with the given hand.
    #[must_use]
    pub fn wipe(mut self, hole: Hole) -> Self {
        for seat in self.seats_mut() {
            seat.reset_cards(hole);
        }
        self
    }

    /// Replaces all players' hole cards EXCEPT the given seat.
    ///
    /// Seat identity is position-indexed (`Turn::Choice(i)` matches seat `i`),
    /// independent of dealer button rotation.
    #[must_use]
    pub fn fix(mut self, hero: Turn, hole: Hole) -> Self {
        self.seats_mut()
            .iter_mut()
            .enumerate()
            .filter(|(i, _)| Turn::Choice(*i) != hero)
            .for_each(|(_, seat)| seat.reset_cards(hole));
        self
    }

    /// Fast-forward to `target` by repeatedly applying `passive()`.
    ///
    /// Used to construct subgame roots at arbitrary streets. Panics if the
    /// target has passed, or if the hand goes terminal/all-in en route.
    #[must_use]
    pub fn ffwd(mut self, target: Street) -> Self {
        let ref mut rng = rand::rng();
        while self.street() < target {
            match self.turn() {
                Turn::Terminal => panic!("reached terminal before target street"),
                Turn::Chance => {
                    let action = self.reveal(rng);
                    self.act(action);
                }
                Turn::Choice(_) => {
                    let action = self.passive();
                    self.act(action);
                }
            }
        }
        debug_assert_eq!(self.street(), target, "overshot target street");
        self
    }
}

/// Public state accessors.
impl<const P: usize> GameN<P> {
    /// Number of players (constant for heads-up).
    pub fn n(&self) -> usize {
        self.seats_ref().len()
    }

    /// Total chips in the pot.
    pub fn pot(&self) -> Chips {
        self.pot
    }

    /// Chips in the pot before this street's bets.
    pub fn banked(&self) -> Chips {
        self.pot() - self.seats_ref().iter().map(Seat::stake).sum::<Chips>()
    }

    /// All player seats.
    pub fn seats(&self) -> [Seat; P] {
        self.seats
    }

    fn seats_ref(&self) -> &[Seat; P] {
        &self.seats
    }

    fn seats_mut(&mut self) -> &mut [Seat; P] {
        &mut self.seats
    }

    fn pot_mut(&mut self) -> &mut Chips {
        &mut self.pot
    }

    fn board_mut(&mut self) -> &mut Board {
        &mut self.board
    }

    pub fn button(&self) -> Position {
        self.dealer
    }

    pub(super) fn ticker(&self) -> Position {
        self.ticker
    }

    fn ticker_mut(&mut self) -> &mut Position {
        &mut self.ticker
    }

    /// Community cards on the board.
    pub fn board(&self) -> Board {
        self.board
    }

    /// Determines whether it's a player's turn, chance node, or terminal.
    pub fn turn(&self) -> Turn {
        if self.must_stop() {
            Turn::Terminal
        } else if self.must_deal() {
            Turn::Chance
        } else {
            Turn::Choice(self.actor_idx())
        }
    }

    /// The seat of the player to act.
    pub fn actor(&self) -> &Seat {
        self.actor_ref()
    }

    /// The current observation from the acting player's perspective.
    pub fn sweat(&self) -> Observation {
        Observation::from((
            Hand::from(self.actor().cards()), //
            Hand::from(self.board()),         //
        ))
    }

    /// The observation from a specific player's perspective.
    pub fn sweat_at(&self, position: usize) -> Observation {
        Observation::from((Hand::from(self.seats_ref()[position].cards()), Hand::from(self.board())))
    }

    /// The dealer position as a turn.
    pub fn dealer(&self) -> Turn {
        Turn::Choice(self.button())
    }

    /// Current street based on board cards.
    pub fn street(&self) -> Street {
        self.board().street()
    }

    /// The acting player's Turn if it's a choice node (None for chance/terminal).
    pub fn player(&self) -> Option<Turn> {
        self.turn().is_choice().then_some(self.turn())
    }

    /// Stack sizes for all seats.
    pub fn stacks(&self) -> [Chips; P] {
        std::array::from_fn(|i| self.seats_ref()[i].stack())
    }

    /// Original stack sizes before current street bets.
    pub fn buyins(&self) -> [Chips; P] {
        std::array::from_fn(|i| self.seats_ref()[i].stack() + self.seats_ref()[i].stake())
    }

    /// Current street stakes for all seats.
    pub fn stakes(&self) -> [Chips; P] {
        std::array::from_fn(|i| self.seats_ref()[i].stake())
    }

    /// Player states for all seats (active/folding).
    pub fn states(&self) -> [State; P] {
        std::array::from_fn(|i| self.seats_ref()[i].state())
    }

    /// Community cards as a list (for display).
    pub fn board_cards(&self) -> Vec<Card> {
        Vec::<Card>::from(Hand::from(self.board()))
    }
}

/// Action validation and application.
impl<const P: usize> GameN<P> {
    /// Applies an action mutably and returns a clone of the new state.
    #[allow(clippy::return_self_not_must_use, reason = "mutates in place; the returned copy is optional")]
    pub fn consume(&mut self, action: Action) -> Self {
        self.act(action);
        *self
    }

    /// Returns a new game state with the action applied. Panics if illegal.
    #[must_use]
    pub fn apply(&self, action: Action) -> Self {
        self.try_apply(action).expect("valid action")
    }

    /// Fallible version of [`apply`](Self::apply).
    pub fn try_apply(&self, action: Action) -> Result<Self, PlayError> {
        if !self.is_allowed(&action) {
            return Err(PlayError::Illegal {
                action,
                turn: self.turn(),
            });
        }
        let mut child = *self;
        child.act(action);
        Ok(child)
    }

    /// All legal actions: empty at terminal, exactly one at chance nodes.
    pub fn legal(&self) -> Vec<Action> {
        let legal = self.options().collect::<Vec<_>>();
        debug_assert!(self.must_stop() || !legal.is_empty());
        legal
    }

    /// [`Self::legal`] without the `Vec`: a terminal yields nothing, a chance node its one deal
    /// or post, a choice node each allowed action in raise, shove, call, fold, check order.
    pub fn options(&self) -> impl Iterator<Item = Action> {
        let stop = self.must_stop();
        let deal = !stop && self.must_deal();
        let post = !stop && !deal && self.must_post();
        let choice = !stop && !deal && !post;
        [
            deal.then(|| self.reveal(&mut rand::rng())),
            post.then(|| self.posts()),
            (choice && self.may_raise()).then(|| self.raise()),
            (choice && self.may_shove()).then(|| self.shove()),
            (choice && self.may_call()).then(|| self.calls()),
            (choice && self.may_fold()).then(|| self.folds()),
            (choice && self.may_check()).then(|| self.check()),
        ]
        .into_iter()
        .flatten()
    }

    /// Applies an action without validation, returning a new state.
    ///
    /// Bypasses `is_allowed()` for server-authoritative actions where
    /// the local game state may have placeholder cards (e.g., client
    /// receives a `Draw` but its random seat cards collide with board).
    #[must_use]
    pub fn force_apply(&self, action: Action) -> Self {
        let mut next = *self;
        next.force_act(action);
        next
    }

    /// Checks if a specific action is legal.
    pub fn is_allowed(&self, action: &Action) -> bool {
        // Bounds-check the two actions with degrees of freedom: `Raise` against min/max raise,
        // `Draw` against the deck and the number of cards.
        match action {
            Action::Raise(raise) => {
                self.may_raise()
                    && self.must_stop().not()
                    && self.must_deal().not()
                    && *raise >= self.to_raise()
                    && *raise < self.to_shove()
            }
            Action::Draw(cards) => {
                self.must_deal()
                    && self.must_stop().not()
                    && cards.clone().all(|c| self.deck().contains(&c))
                    && cards.count() == self.board().street().next().n_revealed()
            }
            other => self.options().any(|action| action == *other),
        }
    }
}

/// Hand-to-hand transitions.
impl<const P: usize> GameN<P> {
    /// Advances to the next hand, or `None` if a player can't cover the BB.
    pub fn continuation(mut self) -> Option<Self> {
        debug_assert_eq!(self.turn(), Turn::Terminal);
        self.settlements()
            .iter()
            .zip(self.seats())
            .all(|(s, seat)| seat.stack() + s.pnl().reward() >= Self::bblind())
            .then(|| {
                self.give_chips();
                self.wipe_board();
                self.wipe_seats();
                self.move_button();
                self.act(self.posts());
                self.act(self.posts());
                self
            })
    }

    fn give_chips(&mut self) {
        for (_, (settlement, seat)) in self
            .settlements()
            .iter()
            .zip(self.seats_mut().iter_mut())
            .enumerate()
            .inspect(|(i, (x, s))| tracing::trace!("{} {} {:>7} {}", i, s.cards(), s.stack(), x.won()))
        {
            seat.win(settlement.pnl().reward());
        }
        *self.pot_mut() = 0;
    }

    fn wipe_board(&mut self) {
        debug_assert_eq!(self.pot(), 0);
        self.board_mut().clear();
    }

    fn wipe_seats(&mut self) {
        debug_assert_eq!(self.pot(), 0);
        debug_assert_eq!(self.street(), Street::Pref);
        let ref mut rng = rand::rng();
        let mut deck = Deck::new();
        for seat in self.seats_mut() {
            seat.reset_state(State::Betting);
            seat.reset_cards(deck.hole(rng));
            seat.reset_stake();
            seat.reset_spent();
        }
    }

    fn move_button(&mut self) {
        debug_assert_eq!(self.pot(), 0);
        debug_assert_eq!(self.seats_ref().len(), self.n());
        debug_assert_eq!(self.street(), Street::Pref);
        *self = Self {
            dealer: (self.button() + 1) % self.n(),
            ticker: usize::from(P != 2),
            ..*self
        };
    }
}

/// Private mutation methods.
impl<const P: usize> GameN<P> {
    /// Core state transition logic.
    pub(super) fn act(&mut self, a: Action) {
        debug_assert!(self.is_allowed(&a));
        self.force_act(a);
    }

    /// Core state transition without validation.
    fn force_act(&mut self, a: Action) {
        match a {
            Action::Check => {
                self.next_player();
            }
            Action::Fold => {
                self.fold();
                self.next_player();
            }
            Action::Call(chips) | Action::Blind(chips) | Action::Raise(chips) | Action::Shove(chips) => {
                self.bet(chips);
                self.next_player();
            }
            Action::Draw(cards) => {
                self.show(cards);
                self.next_player();
                self.next_street();
            }
        }
    }

    fn bet(&mut self, bet: Chips) {
        debug_assert!(self.actor_ref().stack() >= bet);
        *self.pot_mut() += bet;
        self.actor_mut().bet(bet);
        if self.actor_ref().stack() == 0 {
            self.allin();
        }
    }

    fn allin(&mut self) {
        self.actor_mut().reset_state(State::Shoving);
    }

    fn fold(&mut self) {
        self.actor_mut().reset_state(State::Folding);
    }

    fn show(&mut self, hand: Hand) {
        *self.ticker_mut() = 0;
        self.board_mut().add(hand);
    }
}

/// Street and player advancement.
impl<const P: usize> GameN<P> {
    /// Resets per-street stakes when a new street begins.
    fn next_street(&mut self) {
        for seat in self.seats_mut() {
            seat.reset_stake();
        }
    }

    /// Advances to the next active player, skipping folded/all-in players.
    fn next_player(&mut self) {
        if !self.is_everyone_alright() {
            loop {
                *self.ticker_mut() += 1;
                match self.actor_ref().state() {
                    State::Betting => break,
                    State::Folding | State::Shoving => {}
                }
            }
        }
    }
}

/// Termination and continuation predicates.
impl<const P: usize> GameN<P> {
    /// True if the hand is complete (showdown or everyone folded).
    pub fn must_stop(&self) -> bool {
        if self.street() == Street::Rive {
            self.is_everyone_alright()
        } else {
            self.is_everyone_folding()
        }
    }

    /// True if we need to deal the next street's cards.
    pub fn must_deal(&self) -> bool {
        self.street() != Street::Rive && self.is_everyone_alright()
    }

    /// True if blinds have not yet been posted.
    pub fn must_post(&self) -> bool {
        self.street() == Street::Pref && self.pot() < Self::sblind() + Self::bblind()
    }

    /// All players have acted and the pot is right.
    pub(super) fn is_everyone_alright(&self) -> bool {
        self.is_everyone_calling() || self.is_everyone_folding() || self.is_everyone_shoving()
    }

    /// All betting players are in for the same amount.
    pub(super) fn is_everyone_calling(&self) -> bool {
        self.is_everyone_touched() && self.is_everyone_matched()
    }

    /// All players have acted at least once this street.
    pub(super) fn is_everyone_touched(&self) -> bool {
        let bb = if P == 2 { 1 } else { 2 };
        self.ticker() > self.n() + if self.street() == Street::Pref { bb } else { 0 }
    }

    /// All betting players are in for the effective stake.
    pub(super) fn is_everyone_matched(&self) -> bool {
        let stake = self.max_stake();
        self.seats_ref()
            .iter()
            .filter(|s| s.state() == State::Betting)
            .all(|s| s.stake() == stake)
    }

    /// All non-folded players are all-in.
    pub(super) fn is_everyone_shoving(&self) -> bool {
        self.seats_ref()
            .iter()
            .filter(|s| s.state() != State::Folding)
            .all(|s| s.state() == State::Shoving)
    }

    /// Exactly one player remains (all others folded).
    pub(super) fn is_everyone_folding(&self) -> bool {
        self.seats_ref().iter().filter(|s| s.state() != State::Folding).count() == 1
    }

    /// True if folding is a legal option (facing a bet).
    pub fn may_fold(&self) -> bool {
        matches!(self.turn(), Turn::Choice(_)) && self.to_call() > 0
    }

    /// True if calling is legal (facing a bet we can cover).
    pub fn may_call(&self) -> bool {
        matches!(self.turn(), Turn::Choice(_)) && self.may_fold() && self.to_call() < self.to_shove()
    }

    /// True if checking is legal (no bet to call).
    pub fn may_check(&self) -> bool {
        matches!(self.turn(), Turn::Choice(_)) && self.max_stake() == self.actor_ref().stake()
    }

    /// True if raising is legal (have chips beyond the min-raise).
    pub fn may_raise(&self) -> bool {
        matches!(self.turn(), Turn::Choice(_)) && self.to_raise() < self.to_shove()
    }

    /// True if shoving (all-in) is legal.
    pub fn may_shove(&self) -> bool {
        matches!(self.turn(), Turn::Choice(_)) && self.to_shove() > 0
    }
}

/// Bet sizing constraints and action constructors.
impl<const P: usize> GameN<P> {
    /// Chips needed to call the current bet.
    pub fn to_call(&self) -> Chips {
        self.max_stake() - self.actor_ref().stake()
    }

    /// Blind amount to post (SB or BB depending on pot).
    pub fn to_post(&self) -> Chips {
        debug_assert_eq!(self.street(), Street::Pref);
        if self.pot() < Self::sblind() {
            Self::sblind().min(self.actor_ref().stack())
        } else {
            Self::bblind().min(self.actor_ref().stack())
        }
    }

    /// All remaining chips (for all-in).
    pub fn to_shove(&self) -> Chips {
        self.actor_ref().stack()
    }

    /// Minimum legal raise size.
    ///
    /// Computed as: chips to call + max(last raise increment, big blind).
    pub fn to_raise(&self) -> Chips {
        let (most_large_stake, next_large_stake) = self
            .seats_ref()
            .iter()
            .filter(|s| s.state() != State::Folding)
            .map(Seat::stake)
            .fold((0, 0), Self::podium);
        let relative_raise = most_large_stake - self.actor().stake();
        let marginal_raise = most_large_stake - next_large_stake;
        let required_raise = std::cmp::max(marginal_raise, Self::bblind());
        relative_raise + required_raise
    }

    /// Constructs a minimum-raise action.
    pub fn raise(&self) -> Action {
        Action::Raise(self.to_raise())
    }

    /// Constructs an all-in action.
    pub fn shove(&self) -> Action {
        Action::Shove(self.to_shove())
    }

    /// Constructs a call action.
    pub fn calls(&self) -> Action {
        Action::Call(self.to_call())
    }

    /// Constructs a blind-posting action.
    pub fn posts(&self) -> Action {
        Action::Blind(self.to_post())
    }

    /// Constructs a fold action.
    pub fn folds(&self) -> Action {
        Action::Fold
    }

    /// Constructs a check action.
    pub fn check(&self) -> Action {
        Action::Check
    }

    /// Returns check if allowed, otherwise fold.
    pub fn passive(&self) -> Action {
        if self.may_check() { Action::Check } else { Action::Fold }
    }

    /// Deals the next street's cards from the deck.
    ///
    /// Takes an explicit `rng` because it *samples* — it does not recover the
    /// cards a history already dealt. Callers replaying a known line want
    /// `Recall::walk`, whose states carry the real board.
    pub fn reveal<R>(&self, rng: &mut R) -> Action
    where
        R: rand::Rng + ?Sized,
    {
        Action::Draw(self.deck().deal(self.street(), rng))
    }
}

/// Showdown and payout logic.
impl<const P: usize> GameN<P> {
    /// Computes final chip distributions at a terminal node.
    pub fn settlements(&self) -> [Settlement; P] {
        debug_assert!(self.must_stop(), "non terminal game state:\n{self}");
        Showdown::from(std::array::from_fn(|position| self.settlement(position))).settle()
    }

    /// Returns true if this is a showdown (multiple players remain).
    pub fn is_showdown(&self) -> bool {
        self.seats_ref().iter().filter(|s| s.state().is_active()).count() > 1
    }

    fn settlement(&self, position: usize) -> Settlement {
        let seat = &self.seats_ref()[position];
        let strength = Strength::from(Hand::add(Hand::from(seat.cards()), Hand::from(self.board())));
        Settlement::from((seat.spent(), seat.state(), strength))
    }
}

/// Card operations.
impl<const P: usize> GameN<P> {
    /// Deals random cards for the next street.
    pub fn draw<R>(&self, rng: &mut R) -> Hand
    where
        R: rand::Rng + ?Sized,
    {
        self.deck().deal(self.street(), rng)
    }

    /// Returns the remaining deck (all cards not in play).
    pub fn deck(&self) -> Deck {
        let mut removed = Hand::from(self.board());
        for seat in self.seats_ref() {
            removed = Hand::or(removed, Hand::from(seat.cards()));
        }
        Deck::from(removed.complement())
    }
}

/// Position tracking.
impl<const P: usize> GameN<P> {
    /// Index of the player to act.
    pub(super) fn actor_idx(&self) -> Position {
        (self.button() + self.ticker()) % self.n()
    }

    fn actor_ref(&self) -> &Seat {
        self.seats_ref()
            .get(self.actor_idx())
            .expect("index should be in bounds bc modulo")
    }

    fn actor_mut(&mut self) -> &mut Seat {
        let index = self.actor_idx();
        self.seats_mut()
            .get_mut(index)
            .expect("index should be in bounds bc modulo")
    }
}

/// Stack and SPR calculations.
impl<const P: usize> GameN<P> {
    /// Total chips in play (pot + all stacks).
    pub fn total(&self) -> Chips {
        self.pot() + self.seats().iter().map(Seat::stack).sum::<Chips>()
    }

    /// Effective stack: the second-largest stack among live (non-folded) players — the most
    /// chips that can actually be put at risk, since the largest stack has no one left to cover
    /// the excess. Heads-up this is exactly the smaller of the two, so behavior there is
    /// unchanged. With fewer than two live players (terminal-ish states) nothing more can be
    /// contested, so it returns 0.
    pub fn effective(&self) -> Chips {
        self.seats_ref()
            .iter()
            .filter(|s| s.state() != State::Folding)
            .map(Seat::stack)
            .fold((0, 0), Self::podium)
            .1
            .max(0)
    }

    /// Folds a value into a running (largest, second-largest) pair.
    fn podium((most, next): (Chips, Chips), value: Chips) -> (Chips, Chips) {
        if value > most {
            (value, most)
        } else if value > next {
            (most, value)
        } else {
            (most, next)
        }
    }

    /// Stack-to-pot ratio (effective stack / pot).
    pub fn spr(&self) -> f32 {
        match self.pot() {
            0 => 0.0,
            p => f32::from(self.effective()) / f32::from(p),
        }
    }

    /// Maximum stake among all players this street.
    fn max_stake(&self) -> Chips {
        self.seats_ref().iter().map(Seat::stake).max().expect("non-empty seats")
    }
}

/// Blind configuration.
impl<const P: usize> GameN<P> {
    /// Returns the blind posting actions [SB, BB].
    pub const fn blinds() -> [Action; 2] {
        [Action::Blind(Self::sblind()), Action::Blind(Self::bblind())]
    }

    /// Big blind size.
    pub const fn bblind() -> Chips {
        pokerkit::B_BLIND
    }

    /// Small blind size.
    pub const fn sblind() -> Chips {
        pokerkit::S_BLIND
    }
}

/// Abstraction interface: mapping between concrete Actions and abstract Edges.
impl<const P: usize> GameN<P> {
    /// Returns all available edges for current game state.
    /// Expands legal actions into the discretized edge space.
    pub fn choices(&self, depth: usize) -> Path {
        self.options().flat_map(|action| self.unfold(depth, action)).collect()
    }

    /// The [`choices`](Self::choices) with every bet in them once.
    pub fn menu(&self, depth: usize) -> Path {
        self.choices(depth)
            .into_iter()
            .filter(|edge| self.name(*edge, depth) == *edge)
            .collect()
    }

    /// The edge that what `edge` plays here reads back as. Rounded to chips several sizes can be one
    /// bet, and this is the one name it goes by.
    pub fn name(&self, edge: Edge, depth: usize) -> Edge {
        match edge {
            Edge::Draw => edge,
            _ => self.approximate(self.snap(self.actionize(edge)), depth),
        }
    }

    /// Expands an action into edges using the street/depth bet grid.
    /// Non-raise actions map 1:1; raises expand to all grid sizes
    /// available at this `(street, depth)` cell. Only a raise looks the grid up.
    fn unfold(&self, depth: usize, action: Action) -> impl Iterator<Item = Edge> {
        let raise = matches!(action, Action::Raise(_));
        raise
            .then(|| Edge::raises(self.street(), depth))
            .into_iter()
            .flatten()
            .chain((!raise).then(|| Edge::from(action)))
    }

    /// Converts an abstract [`Edge`] back into a concrete [`Action`]. The resulting action may
    /// be illegal; use [`Self::snap`] to coerce.
    ///
    /// [`Self::translate`] reads it back as the same edge — for every arm but one. [`Edge::Draw`] carries
    /// no cards, so there is nothing to recover; sampling a fresh runout is [`Self::reveal`]'s
    /// job, and takes an `rng` to say so. Panics rather than silently dealing.
    pub fn actionize(&self, edge: Edge) -> Action {
        match edge {
            Edge::Fold => Action::Fold,
            Edge::Draw => panic!("Edge::Draw carries no cards; sample a runout with Game::reveal"),
            Edge::Call => Action::Call(self.to_call()),
            Edge::Check => Action::Check,
            Edge::Shove => Action::Shove(self.to_shove()),
            Edge::Open(n) => Action::Raise(n * pokerkit::B_BLIND),
            Edge::Raise(_) => Action::Raise(edge.into_chips(self.pot())),
        }
    }

    /// The on-tree edge `action` reads as. The policy `T` places a raise that [strays](Self::strays)
    /// from the grid, against the street's last cell where the menu has no sizes left.
    pub fn translate<T, R>(&self, action: Action, depth: usize, rng: &mut R) -> Edge
    where
        T: Snapping,
        R: rand::Rng + ?Sized,
    {
        match action {
            Action::Blind(_) => Edge::Call,
            Action::Raise(chips) => self.size(chips, depth).unwrap_or_else(|| {
                if Edge::raises(self.street(), depth).next().is_some() {
                    self.wager(chips, depth).translate::<T, _>(rng)
                } else {
                    self.wager(chips, pokerkit::MAX_RAISE_REPEATS).translate::<Snap, _>(rng)
                }
            }),
            _ => Edge::from(action),
        }
    }

    /// Whether `action` is one no edge of the menu comes to.
    pub fn strays(&self, action: Action, depth: usize) -> bool {
        matches!(action, Action::Raise(chips) if self.size(chips, depth).is_none())
    }

    /// The edge a raise of `chips` really is: the closest within [`GRID_TOLERANCE`], each taken at
    /// what it bets here. A minimum raise can make several alike, and then it is the largest.
    fn size(&self, chips: Chips, depth: usize) -> Option<Edge> {
        Edge::raises(self.street(), depth)
            .chain(std::iter::once(Edge::Shove))
            .filter_map(|edge| match self.snap(self.actionize(edge)) {
                Action::Raise(size) | Action::Shove(size) => {
                    Some((edge, size, size.abs_diff(chips.min(self.to_shove()))))
                }
                _ => None,
            })
            .filter(|(_, size, gap)| f64::from(*gap) <= GRID_TOLERANCE * f64::from(self.pot().max(*size)))
            .max_by_key(|(_, _, gap)| std::cmp::Reverse(*gap))
            .map(|(edge, _, _)| edge)
    }

    /// A raise of `chips` made here, `depth` raises into the street.
    pub fn wager(&self, chips: Chips, depth: usize) -> Raise {
        Raise::new(chips, self.to_shove(), self.pot(), self.street(), depth)
    }

    /// The on-tree edge for an action, under the active [`Translation`]: the one place its name
    /// becomes a [`Snapping`] type.
    pub fn approximate(&self, action: Action, depth: usize) -> Edge {
        match Translation::current() {
            Translation::Snap => self.settle::<Snap>(action, depth),
            Translation::Harmonic => self.settle::<Harmonic>(action, depth),
            Translation::Phargmax => self.settle::<Phargmax>(action, depth),
        }
    }

    /// Seeds the policy's draw by the state and the action, so one bet maps to one edge however
    /// often a decision replays it: a solve's prefix and the hero's key must agree.
    pub(super) fn settle<T>(&self, action: Action, depth: usize) -> Edge
    where
        T: Snapping,
    {
        use rand::SeedableRng;
        use std::hash::BuildHasher;
        let seed = std::hash::BuildHasherDefault::<std::hash::DefaultHasher>::default().hash_one((self, action));
        self.translate::<T, _>(action, depth, &mut rand::rngs::SmallRng::seed_from_u64(seed))
    }

    /// This state as training would hold it, had the raise out of `before` been its on-tree
    /// `edge`: the menus that follow an off-grid size are not ones a blueprint has seen. Itself
    /// when the two disagree on who acts.
    #[must_use]
    pub fn retold(&self, before: &Self, edge: Edge) -> Self {
        Some(edge)
            .filter(Edge::is_aggro)
            .map(|edge| before.apply(before.snap(before.actionize(edge))))
            .filter(|told| told.turn() == self.turn())
            .unwrap_or(*self)
    }

    /// What `edge` means here, chosen as if this were `told`. The answer to an all-in is itself
    /// all-in, so where the bet was only told as one, that answer is a call.
    pub fn reply(&self, told: &Self, edge: Edge) -> Edge {
        if edge.is_shove() && self.may_call() && !told.may_call() {
            Edge::Call
        } else {
            edge
        }
    }

    /// Maps an action to the nearest legal action in the current state.
    ///
    /// Used for CFR traversal where canonical edges may not correspond to
    /// legal actions due to stack/pot differences from prior streets.
    /// Semi-recursive: aggressive actions cascade through the fallback chain
    /// `Raise → Shove → Call → passive`.
    pub fn snap(&self, action: Action) -> Action {
        match action {
            Action::Raise(x) => self.snap_raise(x),
            Action::Shove(_) => self.snap_shove(),
            Action::Call(_) => self.snap_call(),
            Action::Check => self.snap_check(),
            Action::Fold => self.snap_fold(),
            Action::Draw(_) | Action::Blind(_) => action,
        }
    }

    /// A raise at or past the shove threshold, or one the state forbids, is a
    /// shove; one under the minimum is lifted to it.
    fn snap_raise(&self, x: Chips) -> Action {
        if x >= self.to_shove() || !self.may_raise() {
            self.snap(self.shove())
        } else if x < self.to_raise() {
            self.raise()
        } else {
            Action::Raise(x)
        }
    }

    fn snap_shove(&self) -> Action {
        if self.may_shove() {
            self.shove()
        } else if self.may_call() {
            self.calls()
        } else {
            self.passive()
        }
    }

    fn snap_call(&self) -> Action {
        if self.may_call() {
            self.calls()
        } else if self.may_shove() {
            self.shove()
        } else {
            self.passive()
        }
    }

    fn snap_check(&self) -> Action {
        if self.may_check() {
            Action::Check
        } else if self.may_call() {
            self.calls()
        } else {
            self.folds()
        }
    }

    fn snap_fold(&self) -> Action {
        if self.may_fold() { Action::Fold } else { Action::Check }
    }
}

impl<const P: usize> std::fmt::Display for GameN<P> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        for seat in self.seats_ref() {
            writeln!(f, "{:>3} {:>3} {:<6}", seat.state(), seat.cards(), seat.stack())?;
        }
        writeln!(f, "Pot   {}", self.pot())?;
        writeln!(f, "Board {}", self.board())?;
        Ok(())
    }
}

impl Game {
    /// Infinite iterator over actions, resetting on bust.
    pub fn perpetual(self) -> Perpetual {
        Perpetual::new(self)
    }

    /// Iterator over completed hands, stopping when busted.
    pub fn hands(self) -> Hands {
        Hands::new(self)
    }

    /// Iterator over actions, stopping when busted.
    pub fn session(self) -> Session {
        Session::new(self)
    }
}
