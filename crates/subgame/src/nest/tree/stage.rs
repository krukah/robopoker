/// Where a nested game stands against the off-tree action it was built around.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NestStage {
    /// The decision whose menu gains the off-tree action.
    Entry,
    /// Below the off-tree action, which is what the solve is for.
    Detoured,
    /// Below any other action, which only prices the detour's alternatives.
    Declined,
}
