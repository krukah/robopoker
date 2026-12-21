use crate::spar_error::*;
use deuce::*;
use kicker::*;
use pokerkit::*;

/// Slumbot uses 50/100 blinds with 20000 stacks (200 BB deep).
const BBLIND: i64 = 100;
const SBLIND: i64 = 50;
const STACKS: i64 = 20000;
/// Our chip stack when playing Slumbot. Hardcoded to 400 (200 BB at `B_BLIND=2`) to match
/// Slumbot's 200-BB game. The blueprint is trained at `STACK=200` (100 BB); this override only
/// affects the chip math during a Slumbot session so our parser correctly interprets Slumbot's
/// BB-relative bets and `SCALE` lines our `B_BLIND` up with theirs (`B_BLIND * SCALE ==
/// BBLIND`). Strategy lookup degrades gracefully via the pot-relative bet abstraction.
pub const SLUMBOT_STACK: Chips = 400;
/// Integer multiplier from our chip scale to Slumbot's.
const SCALE: i64 = STACKS / (SLUMBOT_STACK as i64);

/// Minimal parser state for converting slumbot action strings.
/// Only used inbound (slumbot -> Action). Encoding uses Game directly.
#[derive(Clone, Copy)]
pub struct ParseState {
    pot: i64,
    stakes: [i64; 2],
    actor: usize,
}

impl ParseState {
    fn new() -> Self {
        Self {
            pot: SBLIND + BBLIND,
            stakes: [SBLIND, BBLIND],
            actor: 0,
        }
    }

    fn pot(&self) -> i64 {
        self.pot
    }

    fn stakes(&self) -> [i64; 2] {
        self.stakes
    }

    fn actor(&self) -> usize {
        self.actor
    }

    fn other(&self) -> usize {
        1 - self.actor()
    }

    fn owed(&self) -> i64 {
        (self.stakes()[self.other()] - self.stakes()[self.actor()]).max(0)
    }

    fn check(&mut self) {
        *self = Self {
            actor: self.other(),
            ..*self
        };
    }

    fn call(&mut self) {
        *self = Self {
            pot: self.pot() + self.owed(),
            stakes: [self.stakes()[self.other()]; 2],
            actor: self.other(),
        };
    }

    fn bet(&mut self, total: i64) {
        *self = Self {
            pot: self.pot() + total - self.stakes()[self.actor()],
            stakes: std::array::from_fn(|seat| if seat == self.actor() { total } else { self.stakes()[seat] }),
            actor: self.other(),
        };
    }

    fn street(&mut self) {
        *self = Self {
            stakes: [0, 0],
            actor: 1,
            ..*self
        };
    }

    fn fraction(&self, total: i64) -> f64 {
        let above = total - self.stakes()[self.actor()] - self.owed();
        let denom = self.pot() + self.owed();
        if denom <= 0 || above <= 0 {
            0.0
        } else {
            Self::real(above) / Self::real(denom)
        }
    }
    /// Advance through a slumbot action string prefix.
    fn advance(&mut self, actions: &str) {
        let mut rest = actions;
        while !rest.is_empty() {
            match rest.as_bytes()[0] {
                b'b' => {
                    let n = rest[1..].chars().take_while(char::is_ascii_digit).count();
                    if let Ok(total) = rest[1..=n].parse::<i64>() {
                        self.bet(total);
                    }
                    rest = &rest[1 + n..];
                }
                b'/' => {
                    self.street();
                    rest = &rest[1..];
                }
                b'k' => {
                    self.check();
                    rest = &rest[1..];
                }
                b'c' => {
                    self.call();
                    rest = &rest[1..];
                }
                _ => {
                    rest = &rest[1..];
                }
            }
        }
    }
    /// Parse a single Slumbot action token.
    fn parse_one(&mut self, token: &str, game: &Game) -> Result<(Action, usize), SparError> {
        let Some(&head) = token.as_bytes().first() else {
            return Err(SparError::EmptyToken);
        };
        match head {
            b'k' => {
                self.check();
                Ok((Action::Check, 1))
            }
            b'f' => Ok((Action::Fold, 1)),
            b'c' => {
                self.call();
                Ok((Action::Call(game.to_call()), 1))
            }
            b'b' => {
                let n = token[1..].chars().take_while(char::is_ascii_digit).count();
                if n == 0 {
                    return Err(SparError::MissingAmount);
                }
                let total = token[1..=n].parse::<i64>()?;
                let fraction = self.fraction(total);
                self.bet(total);
                Ok((ParseState::fraction_to_action(fraction, game), 1 + n))
            }
            ch => Err(SparError::UnknownAction(char::from(ch))),
        }
    }
}

impl ParseState {
    pub fn parse_card(s: &str) -> Result<Card, SparError> {
        Ok(Card::try_from(s)?)
    }

    pub fn parse_hole(cards: &[String]) -> Result<(Card, Card), SparError> {
        if cards.len() != 2 {
            return Err(SparError::HoleCount(cards.len()));
        }
        Ok((ParseState::parse_card(&cards[0])?, ParseState::parse_card(&cards[1])?))
    }

    pub fn parse_board(cards: &[String]) -> Result<Vec<Card>, SparError> {
        cards.iter().map(|s| ParseState::parse_card(s)).collect()
    }

    pub fn arrangement(hole: (Card, Card), board: &[Card]) -> Arrangement {
        [hole.0, hole.1]
            .into_iter()
            .chain(board.iter().copied())
            .collect::<Vec<Card>>()
            .into()
    }

    /// Parse new Slumbot actions (beyond `old` prefix) into our Action sequence.
    pub fn parse_actions(raw: &str, old: &str, game: &Game) -> Result<Vec<Action>, SparError> {
        let suffix = raw.strip_prefix(old).unwrap_or(raw);
        if suffix.is_empty() {
            return Ok(Vec::new());
        }
        let mut parse = ParseState::new();
        parse.advance(old);
        let mut actions = Vec::new();
        let mut state = *game;
        let mut rest = suffix;
        while !rest.is_empty() {
            if rest.starts_with('/') {
                parse.street();
                if state.turn() == Turn::Chance {
                    state = state.apply(state.reveal(&mut rand::rng()));
                }
                rest = &rest[1..];
                continue;
            }
            let (action, consumed) = parse.parse_one(rest, &state)?;
            actions.push(state.snap(action));
            state = state.apply(*actions.last().unwrap());
            rest = &rest[consumed..];
        }
        Ok(actions.into_iter().filter(kicker::Action::is_choice).collect())
    }

    /// Convert a pot-fraction raise into an Action in our chip scale.
    fn fraction_to_action(fraction: f64, game: &Game) -> Action {
        let total = i64::from(game.to_call()) + Self::whole(fraction * f64::from(game.pot() + game.to_call()));
        if total >= i64::from(game.actor().stack()) {
            Action::Shove(game.to_shove())
        } else if total < i64::from(game.to_raise()) {
            Action::Call(game.to_call())
        } else {
            Action::Raise(Chips::try_from(total).expect("a raise below our stack fits in Chips"))
        }
    }

    /// Encode our Action as a Slumbot increment string.
    /// Derives all slumbot-scale values from Game state via SCALE multiplier.
    pub(crate) fn encode_action(action: Action, game: &Game) -> String {
        match action {
            Action::Check => "k".into(),
            Action::Fold => "f".into(),
            Action::Call(_) => "c".into(),
            Action::Shove(n) | Action::Raise(n) => {
                let call = i64::from(game.to_call());
                let base = i64::from(game.pot()) + call;
                let fraction = if base > 0 { Self::real(i64::from(n) - call) / Self::real(base) } else { 1.0 };
                let p = game.turn().position();
                let scall = call * SCALE;
                let sbase = base * SCALE;
                let sremaining = i64::from(game.seats()[p].stack()) * SCALE;
                let sstake = i64::from(game.seats()[p].stake()) * SCALE;
                let smax = sstake + sremaining;
                let sopponent = i64::from(game.stakes().iter().max().copied().unwrap_or(0)) * SCALE;
                let sminraise = sopponent + scall.max(BBLIND);
                if sremaining <= scall {
                    "c".into()
                } else if sminraise >= smax {
                    format!("b{smax}")
                } else {
                    let stotal = sstake + scall + Self::whole(fraction * Self::real(sbase));
                    format!("b{}", stotal.clamp(sminraise, smax))
                }
            }
            _ => unreachable!("unexpected action {:?}", action),
        }
    }

    /// A chip amount as a float. Slumbot amounts are bounded by its 20000-chip stack.
    #[allow(clippy::cast_precision_loss, reason = "amounts are bounded by the 20000-chip stack")]
    fn real(chips: i64) -> f64 {
        chips as f64
    }

    /// A rounded chip amount. Bounded by a stack, so it always fits.
    #[allow(clippy::cast_possible_truncation, reason = "amounts are bounded by the 20000-chip stack")]
    fn whole(chips: f64) -> i64 {
        chips.round() as i64
    }

    /// Map Slumbot's `client_pos` to our Turn.
    /// `client_pos=0` means BB (P1); `client_pos=1` means SB/BTN (P0).
    pub fn pov(position: usize) -> Turn {
        match position {
            0 => Turn::Choice(1),
            1 => Turn::Choice(0),
            _ => unreachable!("invalid client_pos {}", position),
        }
    }

    /// Convert Slumbot winnings (their chips) to bb units.
    pub fn to_bb(chips: i64) -> f64 {
        Self::real(chips) / Self::real(BBLIND)
    }

    /// Convert Slumbot winnings (their chips) to our Chips scale.
    pub fn to_chips(chips: i64) -> Chips {
        Chips::try_from(chips / SCALE).expect("slumbot winnings are bounded by its stack")
    }
}
