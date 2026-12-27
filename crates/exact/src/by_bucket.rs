use crate::*;
use subgame::*;

/// Hands of one blueprint bucket share a strategy, and what each of them learns.
pub struct ByBucket;

impl Grain for ByBucket {
    type Key<Fine>
        = ()
    where
        Fine: Label;

    fn key<Fine>(_: Fine)
    where
        Fine: Label,
    {
    }
}
