use super::super::snapshot::*;
use super::super::*;
use crate::Turn;
use pokerkit::Pacing;

impl Snapshot {
    fn empty() -> Self {
        Self {
            hand: 0,
            phase: Phase::Waiting,
            witness: Witness::initial(Turn::Choice(0)),
            reveals: vec![None, None],
            settlements: vec![],
            history: vec![],
            bank: 0,
        }
    }
}

#[test]
fn snapshot_roundtrips_through_json() {
    let snap = Snapshot::empty();
    let json = serde_json::to_string(&snap).expect("serialize");
    let back: Snapshot = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(snap.hand(), back.hand());
    assert_eq!(snap.phase(), back.phase());
}

#[test]
fn server_message_snapshot_tag() {
    let json = ServerMessage::Snapshot(Snapshot::empty()).to_json();
    assert!(json.contains(r#""type":"snapshot""#));
}

#[test]
fn server_message_welcome_tag() {
    let json = ServerMessage::welcome("room-id", 0, Pacing::default()).to_json();
    assert!(json.contains(r#""type":"welcome""#));
    assert!(json.contains(r#""room":"room-id""#));
    assert!(json.contains(r#""seat":0"#));
}

#[test]
fn server_message_session_end_serializes_reason() {
    let json = ServerMessage::session_end([100; pokerkit::N], Reason::Busted).to_json();
    assert!(json.contains(r#""type":"session_end""#));
    assert!(json.contains(r#""reason":"busted""#));
}
