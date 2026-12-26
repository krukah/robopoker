use super::super::pacing::*;
use crate::*;
use std::time::Duration;

#[test]
fn the_default_pacing_is_the_table_tempo() {
    assert_eq!(Pacing::default(), Pacing::from(Timer::default().with_tempo(Tempo::Table)));
    assert_eq!(Pacing::default().results(), Duration::from_millis(PACE_RESULTS));
}

#[test]
fn tempo_scales_the_beats_but_not_the_players_clock() {
    let brisk = Pacing::from(Timer::default().with_tempo(Tempo::Brisk));
    let slow = Pacing::from(Timer::default().with_tempo(Tempo::Slow));
    assert!(brisk.results() < slow.results());
    assert!(brisk.board() < slow.board());
    assert_eq!(brisk.decision(), slow.decision());
}

#[test]
fn think_time_stays_inside_its_range_and_varies() {
    let pacing = Pacing::default();
    let draws = (0..64).map(|_| pacing.think()).collect::<Vec<_>>();
    let lo = Duration::from_millis(PACE_BOT_THINK_MIN);
    let hi = Duration::from_millis(PACE_BOT_THINK_MAX);
    assert!(draws.iter().all(|d| *d >= lo && *d <= hi));
    assert!(draws.iter().collect::<std::collections::HashSet<_>>().len() > 1);
}

#[test]
fn a_window_turned_off_has_no_window() {
    assert_eq!(Pacing::from(Timer::default().with_window(Window::Off)).decision(), None);
}

#[test]
fn the_bank_refills_a_tenth_per_hand() {
    let pacing = Pacing::from(Timer::default().with_bank(Bank::Minute));
    assert_eq!(pacing.refill(), Duration::from_secs(6));
    assert_eq!(Pacing::default().refill(), Duration::ZERO);
}

/// The whole reason this type is on the wire: a client that guessed the
/// pacing would read the default's ring against another tempo's clock.
#[test]
fn a_ring_reads_the_pacing_it_was_given() {
    assert_eq!(Pacing::default().decision().map(Pacing::seconds), Some(10));
    assert_eq!(Pacing::seconds(Pacing::default().results()), 3);
    assert_eq!(Pacing::seconds(Pacing::from(Timer::default().with_tempo(Tempo::Slow)).results()), 5);
    assert_eq!(Pacing::seconds(Pacing::from(Timer::default().with_tempo(Tempo::Brisk)).results()), 2);
}

#[test]
fn a_partial_second_still_shows_a_second() {
    assert_eq!(Pacing::seconds(Duration::from_millis(1)), 1);
    assert_eq!(Pacing::seconds(Duration::from_millis(1001)), 2);
    assert_eq!(Pacing::seconds(Duration::ZERO), 0);
}

#[test]
fn pacing_survives_the_wire() {
    let sent = Pacing::from(Timer::default().with_tempo(Tempo::Slow).with_window(Window::Off));
    let json = serde_json::to_string(&sent).expect("serialise");
    assert_eq!(serde_json::from_str::<Pacing>(&json).expect("deserialise"), sent);
}

/// A room from before the timer still reads: its fixed window, no bank,
/// and hands that deal themselves.
#[test]
fn an_older_rooms_pacing_still_reads() {
    let json = r#"{"hole":300,"board":450,"reveal":1200,"results":2500,"decision":10000,"think":[500,1500]}"#;
    assert_eq!(serde_json::from_str::<Pacing>(json).expect("deserialise"), Pacing::default());
}
