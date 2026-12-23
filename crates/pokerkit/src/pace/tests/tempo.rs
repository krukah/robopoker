use super::super::tempo::*;

#[test]
fn the_default_tempo_is_the_base_pace() {
    assert_eq!(Tempo::default().scale(1000), 1000);
}

#[test]
fn tempo_orders_the_beats_it_scales() {
    assert!(Tempo::Brisk.scale(1000) < Tempo::Table.scale(1000));
    assert!(Tempo::Table.scale(1000) < Tempo::Slow.scale(1000));
}

#[test]
fn a_zero_beat_stays_zero_at_every_tempo() {
    assert!(Tempo::all().into_iter().all(|t| t.scale(0) == 0));
}
