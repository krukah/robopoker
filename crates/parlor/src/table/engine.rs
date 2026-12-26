use super::*;
use crate::Showdown;
use kicker::*;
use pokerkit::*;
use std::marker::PhantomData;
use std::sync::Arc;
use tokio::sync::Notify;
use tokio::sync::mpsc::*;

pub(crate) type Inbox = (usize, Event);

/// Functional core for a live poker game: state, rules, and player
/// communication. Driven by Room (the imperative shell), which owns
/// persistence. Phase transitions are encoded as typestate.
pub struct Engine<Phase> {
    core: EngineCore,
    phase: PhantomData<Phase>,
}

impl Default for Engine<Seating> {
    fn default() -> Self {
        Self {
            core: {
                let (tx, rx) = unbounded_channel();
                EngineCore::new(tx, rx)
            },
            phase: PhantomData,
        }
    }
}

impl<T> Recall for Engine<T> {
    fn root(&self) -> Game {
        *self.core().live().root()
    }

    fn actions(&self) -> &[Action] {
        self.core().live().actions()
    }
}

/// Phase-agnostic accessors available in any phase.
impl<T> Engine<T> {
    pub(super) fn core(&self) -> &EngineCore {
        &self.core
    }

    fn core_mut(&mut self) -> &mut EngineCore {
        &mut self.core
    }

    fn release(self) -> EngineCore {
        self.core
    }

    fn shift<Q>(self) -> Engine<Q> {
        Engine {
            core: self.release(),
            phase: PhantomData,
        }
    }

    pub fn game(&self) -> Game {
        self.core().live().game()
    }

    pub fn hand(&self) -> u64 {
        self.core().live().epoch()
    }

    pub fn timing(&self) -> Pacing {
        self.core().timing()
    }

    pub fn skip(&self) -> &Arc<Notify> {
        self.core().skip()
    }

    pub fn is_disconnected(&self, pos: usize) -> bool {
        self.core().disconnected().contains(&pos)
    }

    pub fn final_stacks(&self) -> [Chips; N] {
        let game = self.core().live().game();
        let settlements = game.settlements();
        let seats = game.seats();
        std::array::from_fn(|i| seats[i].stack() + settlements[i].pnl().reward())
    }

    pub fn end_session(&self, stacks: [Chips; N], reason: Reason) {
        self.core().push_session_end(stacks, reason);
    }
}

/// Seating phase: accepting players.
impl Engine<Seating> {
    pub fn set_skip(&mut self, skip: Arc<Notify>) {
        *self.core_mut().skip_mut() = skip;
    }

    /// The pacing the room reads at every beat, so a timer the player resets
    /// mid-session lands on the next one.
    pub fn set_pace(&mut self, pace: tokio::sync::watch::Receiver<Pacing>) {
        *self.core_mut().pace_mut() = pace;
    }

    pub fn sit<P>(&mut self, player: P, wire: Option<UnboundedSender<String>>)
    where
        P: Player + 'static,
    {
        let pos = self.core().players().len();
        if player.shows() {
            self.core_mut().showoffs_mut().insert(pos);
        }
        let tx = self.core().tx().clone();
        self.core_mut()
            .players_mut()
            .push(Actor::spawn(pos, Box::new(player), tx));
        self.core_mut().wires_mut().push(wire);
    }

    /// Transition to Dealing phase. Broadcasts hand start and hole cards.
    pub async fn start(mut self) -> Engine<Dealing> {
        self.core_mut().commence().await;
        self.shift()
    }
}

/// Dealing phase: hand in progress.
impl Engine<Dealing> {
    pub fn turn(&self) -> Turn {
        self.core().live().game().turn()
    }

    /// Returns the most recent Draw action, if the last action was a draw.
    pub fn last_draw(&self) -> Option<Action> {
        self.core().live().actions().last().copied().filter(Action::is_chance)
    }

    /// Deal next community cards (chance node).
    pub async fn deal(&mut self) {
        let hand = self.core().live().game().reveal(&mut rand::rng()).hand().unwrap();
        tracing::debug!(?hand, "dealing");
        self.core_mut().live_mut().deal(hand);
        self.core().push_snapshots();
        self.core().interruptible(self.core().timing().board()).await;
    }

    /// Get decision from player at position (choice node).
    /// Returns the action taken and how it was prompted.
    pub async fn ask(&mut self, pos: Position) -> (Action, Prompt) {
        tracing::debug!(seat = pos, "asking for action");
        // Tell the player actor it's their turn so internal Players can decide.
        self.core().unicast(pos, Event::Decision(self.core().recall(pos)));
        // Push fresh snapshot so the wire learns who to_act is + sees legal moves.
        self.core().push_snapshots();
        let (action, prompt) = self.next_action(pos).await;
        // A bot answers instantly, which reads as inhuman. A human seat
        // already has its decision window and needs no pause.
        if !self.core().wired(pos) {
            self.core().interruptible(self.core().timing().think()).await;
        }
        tracing::debug!(
            seat = pos,
            %action,
            timeout = prompt.expired(),
            "player chose"
        );
        self.core_mut().apply_action(action);
        // Action committed: push snapshot reflecting the new state.
        self.core().push_snapshots();
        (action, prompt)
    }

    /// Transition to Showdown phase when hand is terminal.
    pub fn into_showdown(self) -> Engine<Showdown> {
        self.shift()
    }

    async fn next_action(&mut self, pos: Position) -> (Action, Prompt) {
        let start = tokio::time::Instant::now();
        loop {
            match self.poll_action(pos, start).await {
                Some((a, prompt)) if self.core().live().game().is_allowed(&a) => {
                    self.core_mut().spend(pos, start.elapsed(), prompt);
                    return (a, prompt);
                }
                Some((a, _)) => tracing::warn!(seat = pos, action = %a, "action rejected"),
                None => {}
            }
        }
    }

    /// One wait against a deadline measured from `start`, so neither a
    /// rejected action nor a reset timer restarts the player's clock.
    async fn poll_action(&mut self, pos: Position, start: tokio::time::Instant) -> Option<(Action, Prompt)> {
        if self.core_mut().rebase() {
            self.core().push_snapshots();
        }
        let deadline = start + self.core().allowance(pos);
        let mut pace = self.core().pace().clone();
        pace.borrow_and_update();
        tokio::select! {
            biased;
            () = tokio::time::sleep_until(deadline) => {
                tracing::debug!(seat = pos, "player timed out");
                Some((self.core().live().game().passive(), Prompt::Expired))
            }
            Ok(()) = pace.changed() => None,
            inbox = self.core_mut().rx_mut().recv() => inbox.filter(|(j, _)| *j == pos).and_then(|(_, e)| match e {
                Event::Action(action) => Some((action, Prompt::Acted)),
                Event::Disconnect(p) => {
                    self.core_mut().disconnected_mut().insert(p);
                    Some((self.core().live().game().passive(), Prompt::Acted))
                }
                Event::Decision(_) => None,
            }),
        }
    }
}

/// Showdown phase: revealing cards and settling.
impl Engine<Showdown> {
    /// The wait between hands: the results beat, or until the player asks for the next hand
    /// when they deal by hand. Reread whenever the timer changes, so switching either way
    /// mid-wait lands at once. `false` only for a manual wait that ran to abandonment.
    pub async fn rest(&self) -> bool {
        let start = tokio::time::Instant::now();
        let mut pace = self.core().pace().clone();
        loop {
            pace.borrow_and_update();
            let timing = self.core().timing();
            let pause = if timing.manual() {
                std::time::Duration::from_millis(PACE_ABANDON)
            } else {
                timing.results()
            };
            tokio::select! {
                biased;
                () = self.core().skip().notified() => return true,
                () = tokio::time::sleep_until(start + pause) => return !timing.manual(),
                Ok(()) = pace.changed() => {}
            }
        }
    }

    /// Returns true if this is a showdown (multiple players remain).
    pub fn is_showdown(&self) -> bool {
        self.core().live().game().is_showdown()
    }

    /// Executes showdown reveal sequence.
    pub async fn showdown(&mut self) {
        if !self.core().live().game().is_showdown() {
            for &p in &self.core().showoffs().clone() {
                self.reveal(p, true);
            }
            self.core().push_snapshots();
            // A hand dealt by hand waits on the player after settling, so a
            // pause here would only swallow the click that asks for the next.
            if self.core().disconnected().is_empty() && !self.core().timing().manual() {
                tokio::select! {
                    biased;
                    () = self.core().skip().notified() => {},
                    () = tokio::time::sleep(self.core().timing().reveal()) => {},
                }
            }
            return;
        }
        let forced = self.forced_reveals();
        let order = self.showdown_order();
        let mut showed = Vec::new();
        let deadline = tokio::time::Instant::now() + self.core().timing().reveal();
        let skip = self.core().skip().clone();
        loop {
            tokio::select! {
                biased;
                () = tokio::time::sleep_until(deadline) => break,
                () = skip.notified() => break,
                msg = self.core_mut().rx_mut().recv() => {
                    if let Some((pos, _)) = msg
                        && !showed.contains(&pos) && order.contains(&pos) {
                            self.reveal(pos, true);
                            self.core().push_snapshots();
                            showed.push(pos);
                        }
                }
            }
        }
        for p in forced.into_iter().filter(|p| !showed.contains(p)).collect::<Vec<_>>() {
            self.reveal(p, true);
            showed.push(p);
        }
        // Players who never showed are mucking — no event is needed for that.
        self.core().push_snapshots();
    }

    fn reveal(&mut self, seat: Position, show: bool) {
        if show {
            let hole = self.core().live().game().seats()[seat].cards();
            self.core_mut().live_mut().show(seat, hole);
        }
    }

    /// Apply settlement and push hand-end snapshot.
    pub fn settle(&mut self) {
        let settlements = self.core().live().game().settlements();
        tracing::debug!(?settlements, "settle");
        self.core_mut().live_mut().settle(settlements.to_vec());
        self.core_mut().record_hand_closing();
        self.core().push_snapshots();
    }

    /// Advance to next hand or finish.
    ///
    /// The `Err` arm is a typestate branch, not a failure — boxing it to satisfy
    /// `result_large_err` would buy an allocation per hand and say the wrong
    /// thing about what `Finished` means.
    #[allow(clippy::result_large_err, reason = "a typestate branch; boxing it allocates per hand")]
    pub async fn conclude(mut self) -> Result<Engine<Dealing>, Engine<Finished>> {
        if let Some(next) = self.core().live().game().continuation() {
            let epoch = self.core().live().epoch() + 1;
            self.core_mut().live_mut().start(epoch, next);
            self.core_mut().commence().await;
            Ok(self.shift())
        } else {
            tracing::debug!("game over - a player is busted");
            Err(self.shift())
        }
    }

    fn forced_reveals(&self) -> Vec<Position> {
        let settlements = self.core().live().game().settlements();
        self.core()
            .live()
            .game()
            .seats()
            .iter()
            .enumerate()
            .filter(|(_, seat)| seat.state() != State::Folding)
            .filter(|(i, seat)| {
                seat.state() == State::Shoving
                    || settlements.get(*i).is_some_and(|s| s.pnl().reward() > 0)
                    || self.core().showoffs().contains(i)
            })
            .map(|(i, _)| i)
            .collect()
    }

    fn showdown_order(&self) -> Vec<Position> {
        let n = self.core().live().game().n();
        let first = self
            .core()
            .recall(0)
            .aggressor()
            .unwrap_or_else(|| (self.core().live().game().dealer().position() + 1) % n);
        (0..n)
            .map(|i| (first + i) % n)
            .filter(|i| self.core().live().game().seats()[*i].state().is_active())
            .collect()
    }
}
