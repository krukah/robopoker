use crate::*;

/// Reads a finished solve at an info set of the *base* game, whatever the solver wrapped it in, so
/// callers never unwrap a solver's own info sets or edges.
pub trait Harvest {
    /// The base info type, pre-wrapping, which also names its edges.
    type Base: CfrInfo;

    fn harvest(&self, base: Self::Base) -> Harvested<EdgeOf<Self::Base>>;
}
