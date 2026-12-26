use super::*;
use deuce::*;

/// Per-seat authoritative view of the room state at a moment in time.
///
/// The server constructs a `Snapshot` for each connected player after every state change and
/// ships it over the wire. The client renders directly from the latest snapshot — no
/// incremental state machine, no event reconciliation.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Snapshot {
    pub hand: u64,
    pub phase: Phase,
    pub witness: Witness,
    /// Villain hole reveals. Index = seat. Hero's slot is always `None`
    /// (read hero's hole from `witness.seen()`).
    pub reveals: Vec<Option<Hole>>,
    /// Per-seat settlement at hand end. Empty until phase = Settled.
    pub settlements: Vec<Settlement>,
    /// Completed hands in this session, in order.
    pub history: Vec<CompletedHand>,
    /// Milliseconds of time bank this seat holds.
    #[serde(default)]
    pub bank: u64,
}

impl Snapshot {
    pub fn hand(&self) -> u64 {
        self.hand
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn witness(&self) -> &Witness {
        &self.witness
    }

    pub fn reveals(&self) -> &[Option<Hole>] {
        &self.reveals
    }

    pub fn settlements(&self) -> &[Settlement] {
        &self.settlements
    }

    pub fn history(&self) -> &[CompletedHand] {
        &self.history
    }

    fn millis(&self) -> u64 {
        self.bank
    }

    pub fn bank(&self) -> std::time::Duration {
        std::time::Duration::from_millis(self.millis())
    }
}
