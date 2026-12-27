use crate::*;
use std::time::Duration;

/// The wait doubles until five minutes and stays there, however long the outage.
#[test]
fn backoff_doubles_up_to_its_ceiling() {
    let wait = |errors| Mode::Continuous.backoff(errors);
    assert!((1..=8).all(|errors| wait(errors) == Duration::from_secs(1 << errors)));
    assert!(
        [9, 64, u32::MAX]
            .into_iter()
            .all(|errors| wait(errors) == Duration::from_mins(5))
    );
}
