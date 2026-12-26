use mccfr::*;

/// Reads a wrapper's info sets and edges as the ones they wrap.
pub trait Lens {
    type Outer: CfrInfo;
    type Inner: CfrInfo;

    fn info(info: Self::Outer) -> Self::Inner;
    /// The edge a blueprint knows `edge` as, or `None` for one it has no word on.
    fn edge(edge: EdgeOf<Self::Outer>) -> Option<EdgeOf<Self::Inner>>;
}
