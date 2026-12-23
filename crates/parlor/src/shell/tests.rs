use super::context::*;
use kicker::*;

#[test]
fn default_context() {
    let ctx = HandContext::default();
    assert_eq!(ctx.hand_number(), 0);
    assert_eq!(ctx.dealer(), 0);
    assert!(ctx.seats().is_empty());
    assert!(ctx.actions().is_empty());
}

#[test]
fn record_actions() {
    let mut ctx = HandContext::default();
    ctx.record(0, Action::Fold, None);
    ctx.record(1, Action::Check, Some(42));
    assert_eq!(ctx.actions().len(), 2);
    assert_eq!(ctx.actions()[0], (0, Action::Fold, None));
    assert_eq!(ctx.actions()[1], (1, Action::Check, Some(42)));
}
