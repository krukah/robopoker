use super::super::window::*;

#[test]
fn the_default_window_is_the_old_fixed_window() {
    assert_eq!(Window::default().millis(), Some(crate::PACE_DECISION));
}

#[test]
fn only_off_is_untimed() {
    assert!(
        Window::all()
            .into_iter()
            .all(|c| c.millis().is_none() == (c == Window::Off))
    );
}
