use crate::*;
use subgame::*;

/// Every hand keeps its own strategy. Nothing is lost, and each hand must be learned alone.
pub struct ByHand;

impl Grain for ByHand {
    type Key<Fine>
        = Fine
    where
        Fine: Label;

    fn key<Fine>(fine: Fine) -> Fine
    where
        Fine: Label,
    {
        fine
    }
}
