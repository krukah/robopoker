use super::super::regimen::*;
use super::super::*;
use deuce::Street;

/// The fingerprint is a wire format, not a debug string: this exact text is what
/// `fingerprint_pluribus_v1` holds on prod, and the trainer refuses to resume against a
#[test]
fn pluribus_config_is_the_stamped_fingerprint() {
    assert_eq!(
        Pluribus.config().to_string(),
        "N=2;STACK=200;B_BLIND=2;S_BLIND=1;MAX_RAISE_REPEATS=3;OPENS=[2, 3, 4, 5];\
         PLURIBUS_INDICES=[[], [5, 8, 9], [5, 8], [0, 2, 5, 8], [2, 5], [5], [1, 2, 5, 8], \
         [5, 8], [5], [1, 2, 5, 8], [5, 8], [5]];\
         RAISES=[(1, 4), (1, 3), (1, 2), (2, 3), (3, 4), (1, 1), (5, 4), (3, 2), (2, 1), (3, 1)]"
    );
}

/// Both halves of the config travel together — a regime that forgot its own sizing would
/// still produce a well-formed string, so assert the shared constants and the regime's own
#[test]
fn config_carries_both_halves() {
    let config = Slumbot.config();
    assert!(config.to_string().starts_with(&Shape::common().to_string()));
    assert!(config.terms().iter().any(|(k, _)| *k == "SLUMBOT_INDICES"));
}

/// Distinct trees must not share a digest — that is the whole job.
#[test]
fn digests_separate_the_regimes() {
    assert_ne!(Pluribus.digest(), Slumbot.digest());
    assert_eq!(Pluribus.digest().to_string().len(), 16);
}

/// Past the raise cap there is no menu at all, for either regime.
#[test]
fn no_grid_past_the_raise_cap() {
    let past = pokerkit::MAX_RAISE_REPEATS + 1;
    assert_eq!(Pluribus.grid(Street::Flop, past), None);
    assert_eq!(Slumbot.grid(Street::Flop, past), None);
}

/// Preflop depth 0 is the one BB-relative cell; everything else is pot-relative. The axis
/// is the variant, so this is a type-level claim.
#[test]
fn opens_are_the_only_bb_relative_cell() {
    assert!(matches!(Pluribus.grid(Street::Pref, 0), Some(Grid::Opening(_))));
    assert!(matches!(Pluribus.grid(Street::Pref, 1), Some(Grid::Postflop(_))));
    assert!(matches!(Pluribus.grid(Street::Flop, 0), Some(Grid::Postflop(_))));
}
