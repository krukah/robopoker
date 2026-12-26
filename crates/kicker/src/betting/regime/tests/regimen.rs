use super::super::regimen::*;
use super::super::*;
use deuce::Street;

/// The fingerprint is a wire format: this exact text is what `fingerprint_pluribus_v1`
/// holds on a live database.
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
    assert_ne!(Pluribus.digest(), Taper.digest());
    assert_ne!(Taper.digest(), Narrow.digest());
    assert_eq!(Pluribus.digest().to_string().len(), 16);
}

/// Past the raise cap the menu is empty, for either regime.
#[test]
fn no_grid_past_the_raise_cap() {
    let past = pokerkit::MAX_RAISE_REPEATS + 1;
    assert_eq!(Pluribus.grid(Street::Flop, past).edges().next(), None);
    assert_eq!(Slumbot.grid(Street::Flop, past).edges().next(), None);
}

/// The tapered grids only ever remove sizes, so every one of their cells is a subset of the
/// Pluribus cell it replaces.
#[test]
fn tapers_only_remove_sizes() {
    [Street::Pref, Street::Flop, Street::Turn, Street::Rive]
        .into_iter()
        .flat_map(|street| (0..=pokerkit::MAX_RAISE_REPEATS).map(move |depth| (street, depth)))
        .for_each(|(street, depth)| {
            let wide = Pluribus.grid(street, depth).edges().collect::<Vec<_>>();
            [&Taper as &dyn Regimen, &Narrow]
                .into_iter()
                .flat_map(|regime| regime.grid(street, depth).edges())
                .for_each(|edge| assert!(wide.contains(&edge), "{street:?}/{depth}: {edge:?}"));
        });
}

/// Preflop depth 0 is the one BB-relative cell; everything else is pot-relative. The axis
/// is the variant, so this is a type-level claim.
#[test]
fn opens_are_the_only_bb_relative_cell() {
    assert!(matches!(Pluribus.grid(Street::Pref, 0), Grid::Opening(_)));
    assert!(matches!(Pluribus.grid(Street::Pref, 1), Grid::Raising(_)));
    assert!(matches!(Pluribus.grid(Street::Flop, 0), Grid::Raising(_)));
}
