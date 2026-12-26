use super::super::timer::*;
use crate::*;

#[test]
fn a_timer_survives_the_wire() {
    let sent = Timer::default()
        .with_window(Window::Off)
        .with_bank(Bank::Minute)
        .with_advance(Advance::Manual);
    let json = serde_json::to_string(&sent).expect("serialise");
    assert_eq!(serde_json::from_str::<Timer>(&json).expect("deserialise"), sent);
}
