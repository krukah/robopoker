use crate::Label;

/// How finely a solve tells hands apart, as a function on types: what each hand's own `Fine`
/// label becomes in the solve's keys.
pub trait Grain: Send + Sync + 'static {
    type Key<Fine>: Label
    where
        Fine: Label;

    fn key<Fine>(fine: Fine) -> Self::Key<Fine>
    where
        Fine: Label;
}
