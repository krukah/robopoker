use super::*;
use tokio::sync::mpsc::*;

/// Wrapper that runs a Player in its own async task. Handles message passing between Room and
/// Player implementation.
pub struct Actor {
    id: usize,
    player: Box<dyn Player>,
    getter: UnboundedReceiver<Event>,
    sender: UnboundedSender<(usize, Event)>,
}

impl Actor {
    #[must_use]
    pub fn spawn(
        id: usize,
        player: Box<dyn Player>,
        sender: UnboundedSender<(usize, Event)>,
    ) -> UnboundedSender<Event> {
        let (tx, rx) = unbounded_channel();
        let actor = Self {
            id,
            player,
            sender,
            getter: rx,
        };
        let handle = tokio::spawn(actor.run());
        tokio::spawn(async move {
            handle
                .await
                .inspect_err(|e| tracing::error!(seat = id, error = %e, "actor task panicked"))
                .ok();
        });
        tx
    }

    fn id(&self) -> usize {
        self.id
    }

    fn player(&self) -> &dyn Player {
        self.player.as_ref()
    }

    fn player_mut(&mut self) -> &mut dyn Player {
        self.player.as_mut()
    }

    fn getter_mut(&mut self) -> &mut UnboundedReceiver<Event> {
        &mut self.getter
    }

    fn sender(&self) -> &UnboundedSender<(usize, Event)> {
        &self.sender
    }

    #[tracing::instrument(skip_all, fields(seat = self.id()))]
    pub(crate) async fn run(mut self) {
        loop {
            match self.getter_mut().recv().await {
                Some(ref event @ Event::Decision(ref recall)) => {
                    tracing::debug!("received Decision");
                    self.player_mut().notify(event).await;
                    self.act(recall).await;
                    if !self.player().alive() {
                        tracing::debug!("player disconnected");
                        let _ = self.sender().send((self.id(), Event::Disconnect(self.id())));
                        break;
                    }
                }
                Some(ref event) => {
                    tracing::trace!(%event, "received event");
                    self.player_mut().notify(event).await;
                }
                None => break,
            }
        }
    }

    async fn act(&mut self, initial: &kicker::Witness) {
        tracing::debug!("calling decide");
        let pace = self.player().pace();
        let mut recall = initial.clone();
        let action = loop {
            let outcome = {
                let Self { player, getter, .. } = self;
                let decide = player.decide(&recall);
                tokio::pin!(decide);
                loop {
                    tokio::select! {
                        biased;
                        action = &mut decide => break Outcome::Decided(action),
                        event = getter.recv() => {
                            if let Some(Event::Decision(next)) = event {
                                break Outcome::Restart(next);
                            }
                        }
                    }
                }
            };
            match outcome {
                Outcome::Decided(action) => break action,
                Outcome::Restart(next) => {
                    tracing::debug!("restarting decide (stale recall replaced)");
                    recall = next;
                }
            }
        };
        tracing::debug!(%action, "decided");
        tokio::time::sleep(pace).await;
        let _ = self.sender().send((self.id(), Event::Action(action)));
    }
}
