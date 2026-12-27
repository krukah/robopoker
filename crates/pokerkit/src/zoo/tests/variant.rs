use super::super::*;
use std::collections::HashSet;

/// A label is a whole identity, so it reads back as its own variant and no two agree.
#[test]
fn labels_are_identities() {
    assert!(Variant::all().all(|v| Variant::parse(v.label()) == Some(v)));
    assert_eq!(Variant::all().map(Variant::uuid).collect::<HashSet<_>>().len(), Variant::all().count());
}

/// Hands are on record under these names, and no bot may take one again.
#[test]
fn spent_labels_name_nobody() {
    assert!(
        ["base", "dirac", "depth", "world", "depth+world", "depth+world+dirac"]
            .into_iter()
            .all(|label| Variant::parse(label).is_none())
    );
}

/// What the browser posts to open a table.
#[test]
fn a_bot_is_two_flags_on_the_wire() {
    assert_eq!(serde_json::to_string(&Bot::default()).expect("json"), r#"{"search":true,"dirac":false}"#);
}
