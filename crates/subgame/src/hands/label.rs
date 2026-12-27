/// Any value that can key a table.
pub trait Label: Copy + Ord + Send + Sync + std::fmt::Debug + std::hash::Hash + 'static {}
impl<T> Label for T where T: Copy + Ord + Send + Sync + std::fmt::Debug + std::hash::Hash + 'static {}
