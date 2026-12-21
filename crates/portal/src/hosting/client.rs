use kicker::Action;
use kicker::Recall;
use kicker::ServerMessage;
use kicker::Witness;
use parlor::Player;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use tokio::sync::Mutex;
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::sync::mpsc::UnboundedSender;

/// Network player that communicates via tokio channels. Designed to bridge WebSocket
/// connections to the Room actor system.
///
/// `tx` ships JSON `ServerMessages` to the WebSocket client. `rx` receives action strings from
/// the WebSocket client.
pub struct Client {
    tx: UnboundedSender<String>,
    rx: Arc<Mutex<UnboundedReceiver<String>>>,
    pulse: Arc<AtomicBool>,
}

impl Client {
    pub fn new(tx: UnboundedSender<String>, rx: Arc<Mutex<UnboundedReceiver<String>>>) -> Self {
        Self {
            tx,
            rx,
            pulse: Arc::new(AtomicBool::new(true)),
        }
    }

    fn tx(&self) -> &UnboundedSender<String> {
        &self.tx
    }

    fn rx(&self) -> &Mutex<UnboundedReceiver<String>> {
        &self.rx
    }

    fn pulse(&self) -> &AtomicBool {
        &self.pulse
    }

    fn send(&self, msg: &ServerMessage) {
        let _ = self.tx().send(msg.to_json());
    }
}

#[async_trait::async_trait]
impl Player for Client {
    fn alive(&self) -> bool {
        self.pulse().load(Ordering::SeqCst)
    }

    async fn decide(&mut self, recall: &Witness) -> Action {
        let legal = recall.head().legal();
        loop {
            match self.rx().lock().await.recv().await {
                None => {
                    self.pulse().store(false, Ordering::SeqCst);
                    return recall.head().passive();
                }
                Some(s) => match Action::try_from(s.as_str()) {
                    Err(reason) => {
                        self.send(&ServerMessage::rejected(&reason.to_string(), legal.clone()));
                    }
                    Ok(a) if !recall.head().is_allowed(&a) => {
                        self.send(&ServerMessage::rejected("illegal action", legal.clone()));
                    }
                    Ok(a) => return a,
                },
            }
        }
    }
}
