use super::*;
use bouncer::Lurker;
use kicker::ServerMessage;
use parlor::VariantExt;
use parlor::*;
use pokerkit::ID;
use pokerkit::Pacing;
use pokerkit::Timer;
use pokerkit::Variant;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::sync::RwLock;
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::sync::mpsc::UnboundedSender;
use tokio_postgres::Client;

type Tx = UnboundedSender<String>;
type Rx = Arc<Mutex<UnboundedReceiver<String>>>;

/// Manages active game rooms and their lifecycles.
///
/// `blueprint` is optional: a backend may run without the heavy in-memory
/// hydration step, but then it seats no live opponent, since every
/// [`Variant::live_spawnable`] one plays from the blueprint.
pub struct Casino {
    db: Arc<Client>,
    blueprint: Option<&'static dyn parlor::Model>,
    rooms: RwLock<HashMap<ID<Room>, RoomHandle>>,
}

impl Casino {
    pub fn new(db: Arc<Client>) -> Self {
        Self {
            db,
            blueprint: None,
            rooms: RwLock::new(HashMap::new()),
        }
    }

    #[must_use]
    pub fn with_blueprint(self, blueprint: Option<&'static dyn parlor::Model>) -> Self {
        Self { blueprint, ..self }
    }

    fn db(&self) -> &Arc<Client> {
        &self.db
    }

    fn blueprint(&self) -> Option<&'static dyn parlor::Model> {
        self.blueprint
    }

    fn rooms(&self) -> &RwLock<HashMap<ID<Room>, RoomHandle>> {
        &self.rooms
    }
}

impl Casino {
    /// Opens a new room with HTTP client vs the chosen [`Variant`].
    /// Spawns the room task (waits for start signal) and returns the room ID.
    pub async fn start(self: &Arc<Self>, variant: Variant) -> Result<ID<Room>, CasinoError> {
        if !variant.live_spawnable() {
            return Err(CasinoError::Unspawnable(variant));
        }
        if variant.requires_blueprint() && self.blueprint().is_none() {
            return Err(CasinoError::Blueprint(variant));
        }
        let id = ID::default();
        let mut engine = Engine::<Seating>::default();
        let (handle, client, mirror, skip, pace, start) = RoomChannels::pair(id, Pacing::default()).into_parts();
        engine.set_skip(skip);
        engine.set_pace(pace);
        let mut room = Room::new(id, 2, self.db().clone());
        self.db().create_room(&room).await?;
        self.rooms().write().await.insert(id, handle);
        room.sit(&mut engine, client, Lurker::default(), Some(mirror));
        let player = variant.into_player(self.blueprint());
        room.sit(&mut engine, player, variant.user(), None);
        let task = tokio::spawn(room.run(engine, start));
        let casino = self.clone();
        tokio::spawn(async move {
            let _ = task.await;
            let _ = casino.close(id).await;
            tracing::debug!(room = %id, "room cleaned up");
        });
        tracing::debug!(room = %id, variant = variant.label(), "created room");
        Ok(id)
    }

    /// Closes a room and removes it from the casino.
    pub async fn close(&self, id: ID<Room>) -> Result<(), CasinoError> {
        self.rooms()
            .write()
            .await
            .remove(&id)
            .as_ref()
            .map(RoomHandle::abort)
            .ok_or(CasinoError::Missing)
    }

    /// Gets channel endpoints and start signal for WebSocket bridging.
    pub async fn channels(
        &self,
        id: ID<Room>,
    ) -> Result<
        (
            Tx,
            Rx,
            Arc<tokio::sync::Notify>,
            Option<tokio::sync::oneshot::Sender<()>>,
            tokio::sync::watch::Sender<Pacing>,
        ),
        CasinoError,
    > {
        self.rooms()
            .write()
            .await
            .get_mut(&id)
            .map(|h| (h.tx(), h.rx(), h.skip(), h.start(), h.pace()))
            .ok_or(CasinoError::Missing)
    }

    /// Spawns WebSocket bridge between client and room channels.
    /// Sends start signal to room when first client connects. Two texts never
    /// reach the player: `skip`, and `timer {json}`, which repaces the room
    /// and is answered with the [`Pacing`] it now runs at.
    pub async fn bridge(
        &self,
        id: ID<Room>,
        mut session: actix_ws::Session,
        mut streams: actix_ws::MessageStream,
    ) -> Result<(), CasinoError> {
        use futures::StreamExt;
        let (tx, rx, skip, start, pace) = self.channels(id).await?;
        session
            .text(ServerMessage::welcome(&id.to_string(), 0, *pace.borrow()).to_json())
            .await?;
        start.map(|s| s.send(()));
        tracing::debug!(bridge = %id, "connected");
        let task = actix_web::rt::spawn(async move {
            'sesh: loop {
                tokio::select! {
                    biased;
                    msg = async { rx.lock().await.recv().await } => match msg {
                        Some(json) => if session.text(json).await.is_err() {
                            tracing::warn!(bridge = %id, "send to client failed");
                            break 'sesh;
                        },
                        None => break 'sesh,
                    },
                    msg = streams.next() => match msg {
                        Some(Ok(actix_ws::Message::Text(text))) => {
                            if &*text == "skip" {
                                skip.notify_one();
                            } else if let Some(timer) = text.strip_prefix("timer ").and_then(|t| serde_json::from_str::<Timer>(t).ok()) {
                                let pacing = Pacing::from(timer);
                                pace.send_replace(pacing);
                                if session.text(ServerMessage::paced(pacing).to_json()).await.is_err() {
                                    break 'sesh;
                                }
                            } else if tx.send(text.to_string()).is_err() {
                                break 'sesh;
                            }
                        },
                        Some(Ok(actix_ws::Message::Close(reason))) => {
                            tracing::debug!(bridge = %id, ?reason, "client closed");
                            break 'sesh;
                        },
                        Some(Err(e)) => {
                            tracing::warn!(bridge = %id, error = ?e, "read error");
                            break 'sesh;
                        },
                        None => break 'sesh,
                        _ => {}
                    },
                }
            }
            tracing::debug!(bridge = %id, "disconnected");
        });
        self.rooms()
            .write()
            .await
            .get_mut(&id)
            .map(|h| h.watch(task.abort_handle()));
        Ok(())
    }
}
