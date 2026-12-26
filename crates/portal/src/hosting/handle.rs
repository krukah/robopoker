use parlor::Room;
use pokerkit::ID;
use pokerkit::Pacing;
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::sync::Notify;
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::sync::mpsc::UnboundedSender;
use tokio::sync::oneshot;
use tokio::sync::watch;

/// Handle to communicate with a running room.
/// Stores channel endpoints for bridging WebSocket to Client player.
pub struct RoomHandle {
    id: ID<Room>,
    pace: watch::Sender<Pacing>,
    tx: UnboundedSender<String>,
    rx: Arc<Mutex<UnboundedReceiver<String>>>,
    skip: Arc<Notify>,
    start: Option<oneshot::Sender<()>>,
    bridge: Option<tokio::task::AbortHandle>,
}

impl RoomHandle {
    pub fn new(
        id: ID<Room>,
        pace: watch::Sender<Pacing>,
        tx: UnboundedSender<String>,
        rx: Arc<Mutex<UnboundedReceiver<String>>>,
        skip: Arc<Notify>,
        start: oneshot::Sender<()>,
    ) -> Self {
        Self {
            id,
            pace,
            tx,
            rx,
            skip,
            start: Some(start),
            bridge: None,
        }
    }

    pub fn id(&self) -> ID<Room> {
        self.id
    }

    /// How the room it fronts is paced, and the way to repace it: the engine
    /// reads the other end at every beat.
    pub fn pace(&self) -> watch::Sender<Pacing> {
        self.pace.clone()
    }

    pub fn tx(&self) -> UnboundedSender<String> {
        self.tx.clone()
    }

    pub fn rx(&self) -> Arc<Mutex<UnboundedReceiver<String>>> {
        self.rx.clone()
    }

    pub fn skip(&self) -> Arc<Notify> {
        self.skip.clone()
    }

    /// The start signal, which fires once. Taking it is the point: the
    /// second connection to a room must not start it again.
    pub fn start(&mut self) -> Option<oneshot::Sender<()>> {
        self.start.take()
    }

    fn bridge(&self) -> Option<&tokio::task::AbortHandle> {
        self.bridge.as_ref()
    }

    fn bridge_mut(&mut self) -> &mut Option<tokio::task::AbortHandle> {
        &mut self.bridge
    }

    /// A reconnect aborts the previous bridge: left running, it would keep
    /// draining the shared `rx` and split broadcasts with the new session.
    pub fn watch(&mut self, bridge: tokio::task::AbortHandle) {
        self.bridge_mut()
            .replace(bridge)
            .as_ref()
            .map(tokio::task::AbortHandle::abort);
    }

    pub fn abort(&self) {
        self.bridge().map(tokio::task::AbortHandle::abort);
    }
}
