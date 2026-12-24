use super::super::action::*;
use deuce::*;

#[test]
fn bijective_u32() {
    for action in [
        Action::Raise(1),
        Action::Blind(2),
        Action::Call(32767),
        Action::Shove(1738),
        Action::Draw(Hand::try_from("2c Th As").unwrap()),
    ] {
        assert_eq!(action, Action::from(u32::from(action)));
    }
}
