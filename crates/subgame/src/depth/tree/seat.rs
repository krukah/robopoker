/// A side of the frontier game, which each player keeps whoever picks first.
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub enum DepthSeat {
    Internal,
    External,
}

impl DepthSeat {
    #[must_use]
    pub fn other(self) -> Self {
        match self {
            Self::Internal => Self::External,
            Self::External => Self::Internal,
        }
    }
}
