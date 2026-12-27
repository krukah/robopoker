/// What an off-tree payload needs to be part of an edge and of a public state. It is raw data, not
/// a game action: that is the [`NestEdge`](crate::NestEdge) around it.
pub trait OffPayload: Copy + Eq + Ord + std::hash::Hash + std::fmt::Debug + Send + Sync + 'static {}
impl<T> OffPayload for T where T: Copy + Eq + Ord + std::hash::Hash + std::fmt::Debug + Send + Sync + 'static {}
