use super::super::adversary::*;

/// The `bot:slumbot` UUID predates this type and is referenced by every hand `spar` has
/// ever recorded. It must not move.
#[test]
fn slumbot_identity_is_frozen() {
    assert_eq!(Adversary::Slumbot.username(), "bot:slumbot");
    assert_eq!(Adversary::Slumbot.uuid(), uuid::Uuid::new_v5(&crate::VARIANT_NAMESPACE, b"bot:slumbot"));
}

/// Distinct services never collide in the identity space.
#[test]
fn services_are_distinct() {
    assert_ne!(Adversary::Slumbot.uuid(), Adversary::Wizard.uuid());
}
