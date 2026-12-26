use super::*;
use kicker::*;
use pokerkit::*;
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Notify;
use tokio::sync::mpsc::*;
use tokio::sync::watch;

/// Shared state across all engine phases.
pub(crate) struct EngineCore {
    live: LiveGame,
    pace: watch::Receiver<Pacing>,
    banks: [Duration; N],
    cap: Duration,
    skip: Arc<Notify>,
    tx: UnboundedSender<Inbox>,
    rx: UnboundedReceiver<Inbox>,
    players: Vec<UnboundedSender<Event>>,
    wires: Vec<Option<UnboundedSender<String>>>,
    history: Vec<CompletedHand>,
    disconnected: HashSet<usize>,
    showoffs: HashSet<usize>,
}

impl EngineCore {
    pub(crate) fn new(tx: UnboundedSender<Inbox>, rx: UnboundedReceiver<Inbox>) -> Self {
        Self {
            live: LiveGame::default(),
            pace: watch::channel(Pacing::default()).1,
            banks: [Duration::ZERO; N],
            cap: Duration::ZERO,
            skip: Arc::new(Notify::new()),
            tx,
            rx,
            players: Vec::new(),
            wires: Vec::new(),
            history: Vec::new(),
            disconnected: HashSet::new(),
            showoffs: HashSet::new(),
        }
    }

    pub(crate) async fn interruptible(&self, duration: std::time::Duration) {
        tokio::select! {
            biased;
            () = self.skip().notified() => {},
            () = tokio::time::sleep(duration) => {},
        }
    }

    pub(crate) fn apply_action(&mut self, action: Action) {
        self.live_mut().act(action);
    }

    pub(crate) fn recall(&self, pos: Position) -> Witness {
        let cards = self
            .live()
            .game()
            .seats()
            .get(pos)
            .unwrap()
            .cards()
            .into_iter()
            .chain(self.live().dealt())
            .collect::<Vec<_>>();
        self.live().actions().iter().copied().filter(Action::is_choice).fold(
            Witness::initial_with(
                Turn::Choice(pos),
                Arrangement::from(cards),
                self.live().root().buyins(),
                self.live().root().dealer().position(),
            ),
            |r, a| r.push(a),
        )
    }

    fn snapshot(&self, pos: Position) -> Snapshot {
        Snapshot {
            hand: self.live().epoch(),
            phase: self.live().phase(),
            witness: self.recall(pos),
            reveals: (0..self.live().holes().len())
                .map(|i| if i == pos { None } else { self.live().shown(i) })
                .collect(),
            settlements: self.live().settlements().to_vec(),
            history: self.history().clone(),
            bank: self.banks().get(pos).map_or(0, |b| b.as_millis() as u64),
        }
    }

    pub(crate) fn push_snapshots(&self) {
        for pos in 0..self.wires().len() {
            self.send_wire(pos, &ServerMessage::Snapshot(self.snapshot(pos)));
        }
    }

    pub(crate) fn push_session_end(&self, stacks: [Chips; N], reason: Reason) {
        for pos in 0..self.wires().len() {
            self.send_wire(pos, &ServerMessage::session_end(stacks, reason));
        }
    }

    fn send_wire(&self, pos: Position, msg: &ServerMessage) {
        if let Some(tx) = self.wires().get(pos).and_then(Option::as_ref)
            && let Err(e) = tx.send(msg.to_json())
        {
            tracing::warn!(seat = pos, error = ?e, "wire send failed");
        }
    }

    pub(crate) fn record_hand_closing(&mut self) {
        let hand = CompletedHand {
            epoch: self.live().epoch(),
            settlements: self.live().settlements().to_vec(),
        };
        self.history_mut().push(hand);
    }

    pub(crate) async fn commence(&mut self) {
        self.refill();
        self.interruptible(self.timing().hole()).await;
        for i in 0..self.players().len() {
            let hole = self.live().game().seats()[i].cards();
            self.live_mut().deal_hole(i, hole);
        }
        self.push_snapshots();
    }

    /// A bank the player resized starts full at its new size. Returns whether
    /// it did, so a caller mid-decision knows to tell the wire.
    pub(crate) fn rebase(&mut self) -> bool {
        let cap = self.timing().bank();
        (cap != self.cap())
            .then(|| {
                *self.cap_mut() = cap;
                *self.banks_mut() = [cap; N];
            })
            .is_some()
    }

    pub(super) fn refill(&mut self) {
        if !self.rebase() {
            let cap = self.cap();
            let refill = self.timing().refill();
            self.banks_mut().iter_mut().for_each(|b| *b = (*b + refill).min(cap));
        }
    }

    pub(crate) fn wired(&self, pos: Position) -> bool {
        self.wires().get(pos).is_some_and(Option::is_some)
    }

    /// How long a seat may take over one decision: a bot's cap, an untimed
    /// player's abandonment, or a timed player's clock plus their bank.
    pub(crate) fn allowance(&self, pos: Position) -> Duration {
        match (self.wired(pos), self.timing().decision()) {
            (false, _) => Duration::from_millis(PACE_DECISION),
            (true, None) => Duration::from_millis(PACE_ABANDON),
            (true, Some(clock)) => clock + self.banks().get(pos).copied().unwrap_or_default(),
        }
    }

    /// Draws down the bank by whatever a decision ran past the clock.
    pub(crate) fn spend(&mut self, pos: Position, elapsed: Duration, prompt: Prompt) {
        if let (true, Some(clock)) = (self.wired(pos), self.timing().decision())
            && let Some(bank) = self.banks_mut().get_mut(pos)
        {
            *bank = if prompt.expired() {
                Duration::ZERO
            } else {
                bank.saturating_sub(elapsed.saturating_sub(clock))
            };
        }
    }

    pub(crate) fn unicast(&self, i: usize, event: Event) {
        tracing::trace!(seat = i, %event, "unicast");
        match self.players().get(i).map(|inbox| inbox.send(event)) {
            Some(Ok(())) => {}
            Some(Err(e)) => tracing::warn!(seat = i, error = ?e, "unicast failed"),
            None => tracing::warn!(seat = i, "unicast: no such player"),
        }
    }
}

impl Recall for EngineCore {
    fn root(&self) -> Game {
        *self.live().root()
    }

    fn actions(&self) -> &[Action] {
        self.live().actions()
    }
}

impl EngineCore {
    pub fn live_mut(&mut self) -> &mut LiveGame {
        &mut self.live
    }

    pub fn live(&self) -> &LiveGame {
        &self.live
    }

    fn history(&self) -> &Vec<CompletedHand> {
        &self.history
    }

    fn history_mut(&mut self) -> &mut Vec<CompletedHand> {
        &mut self.history
    }

    pub fn timing(&self) -> Pacing {
        *self.pace().borrow()
    }

    pub fn pace(&self) -> &watch::Receiver<Pacing> {
        &self.pace
    }

    pub fn pace_mut(&mut self) -> &mut watch::Receiver<Pacing> {
        &mut self.pace
    }

    fn banks(&self) -> &[Duration; N] {
        &self.banks
    }

    fn banks_mut(&mut self) -> &mut [Duration; N] {
        &mut self.banks
    }

    fn cap(&self) -> Duration {
        self.cap
    }

    fn cap_mut(&mut self) -> &mut Duration {
        &mut self.cap
    }

    pub fn skip_mut(&mut self) -> &mut Arc<Notify> {
        &mut self.skip
    }

    pub fn skip(&self) -> &Arc<Notify> {
        &self.skip
    }

    pub fn tx(&self) -> &UnboundedSender<Inbox> {
        &self.tx
    }

    pub fn rx_mut(&mut self) -> &mut UnboundedReceiver<Inbox> {
        &mut self.rx
    }

    pub fn players_mut(&mut self) -> &mut Vec<UnboundedSender<Event>> {
        &mut self.players
    }

    pub fn players(&self) -> &Vec<UnboundedSender<Event>> {
        &self.players
    }

    pub fn wires(&self) -> &Vec<Option<UnboundedSender<String>>> {
        &self.wires
    }

    pub fn wires_mut(&mut self) -> &mut Vec<Option<UnboundedSender<String>>> {
        &mut self.wires
    }

    pub fn disconnected_mut(&mut self) -> &mut HashSet<usize> {
        &mut self.disconnected
    }

    pub fn disconnected(&self) -> &HashSet<usize> {
        &self.disconnected
    }

    pub fn showoffs_mut(&mut self) -> &mut HashSet<usize> {
        &mut self.showoffs
    }

    pub fn showoffs(&self) -> &HashSet<usize> {
        &self.showoffs
    }
}
