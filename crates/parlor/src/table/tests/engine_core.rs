use super::super::engine_core::*;
use super::super::*;
use pokerkit::*;
use std::time::Duration;
use tokio::sync::mpsc::*;
use tokio::sync::watch;

impl EngineCore {
    /// Seat 0 on the wire and seat 1 a bot, paced by `timer`, with the pacing's other end.
    fn timed(timer: Timer) -> (Self, watch::Sender<Pacing>) {
        let (tx, rx) = unbounded_channel();
        let (paces, pace) = watch::channel(Pacing::from(timer));
        let mut core = Self::new(tx, rx);
        *core.pace_mut() = pace;
        core.wires_mut().push(Some(unbounded_channel().0));
        core.wires_mut().push(None);
        core.rebase();
        (core, paces)
    }
}

#[test]
fn a_bot_answers_to_the_fixed_cap() {
    let (core, _) = EngineCore::timed(Timer::default().with_window(Window::Off));
    assert_eq!(core.allowance(1), Duration::from_millis(PACE_DECISION));
}

#[test]
fn an_untimed_player_waits_until_abandoned() {
    let (core, _) = EngineCore::timed(Timer::default().with_window(Window::Off));
    assert_eq!(core.allowance(0), Duration::from_millis(PACE_ABANDON));
}

#[test]
fn a_timed_player_gets_their_window_and_their_bank() {
    let (core, _) = EngineCore::timed(Timer::default().with_bank(Bank::Minute));
    assert_eq!(core.allowance(0), Duration::from_secs(70));
}

#[test]
fn only_time_past_the_window_draws_on_the_bank() {
    let (mut core, _) = EngineCore::timed(Timer::default().with_bank(Bank::Minute));
    core.spend(0, Duration::from_secs(25), Prompt::Acted);
    assert_eq!(core.allowance(0), Duration::from_secs(55));
    core.spend(0, Duration::from_secs(5), Prompt::Acted);
    assert_eq!(core.allowance(0), Duration::from_secs(55));
    core.spend(0, Duration::from_secs(70), Prompt::Expired);
    assert_eq!(core.allowance(0), Duration::from_secs(10));
}

#[test]
fn every_hand_refills_a_tenth_up_to_the_cap() {
    let (mut core, _) = EngineCore::timed(Timer::default().with_bank(Bank::Minute));
    core.spend(0, Duration::from_secs(40), Prompt::Acted);
    core.refill();
    assert_eq!(core.allowance(0), Duration::from_secs(46));
    (0..10).for_each(|_| core.refill());
    assert_eq!(core.allowance(0), Duration::from_secs(70));
}

#[test]
fn a_resized_bank_starts_full() {
    let (mut core, paces) = EngineCore::timed(Timer::default().with_bank(Bank::Minute));
    core.spend(0, Duration::from_secs(70), Prompt::Expired);
    paces.send_replace(Pacing::from(Timer::default().with_bank(Bank::Two)));
    assert!(core.rebase());
    assert_eq!(core.allowance(0), Duration::from_secs(130));
    assert!(!core.rebase());
}
