//! NLHE edge type: discretized betting actions.
use kicker::Action;
use kicker::Edge;
use kicker::Odds;
use mccfr::*;
use monge::Support;
use pokerkit::Probability;
use pokerkit::Utility;

/// NLHE edge for CFR tree traversal: a newtype over `kicker::Edge`.
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct NlheEdge(Edge);

impl NlheEdge {
    /// Choice edges in the full bet grid: fold, check, call, shove, every open, every raise.
    pub const CHOICES: usize = 4 + pokerkit::OPENS.len() + pokerkit::RAISES.len();

    /// This choice edge's fixed position in `0..CHOICES`: its `u8` code less the two below it
    /// (none, and `Draw`).
    #[must_use]
    pub fn index(&self) -> usize {
        debug_assert!(self.is_choice(), "chance edges have no index");
        u8::from(self.0) as usize - 2
    }

    /// True if this is a player decision (not a chance node).
    #[must_use]
    pub fn is_choice(&self) -> bool {
        self.0.is_choice()
    }
    /// True if this is a chance node (Draw).
    #[must_use]
    pub fn is_chance(&self) -> bool {
        self.0.is_chance()
    }
    /// True if this is an aggressive action (raise or shove).
    #[must_use]
    pub fn is_aggro(&self) -> bool {
        self.0.is_aggro()
    }
    /// True if this is a shove (all-in).
    #[must_use]
    pub fn is_shove(&self) -> bool {
        self.0.is_shove()
    }
    /// True if this is a raise (not all-in).
    #[must_use]
    pub fn is_raise(&self) -> bool {
        self.0.is_raise()
    }
}

impl Support for NlheEdge {}
impl CfrEdge for NlheEdge {
    fn default_policy(&self) -> Probability {
        self.0.policy().0
    }

    fn default_regret(&self) -> Utility {
        self.0.regret().1
    }
}

impl From<Edge> for NlheEdge {
    fn from(edge: Edge) -> Self {
        Self(edge)
    }
}
impl From<NlheEdge> for Edge {
    fn from(edge: NlheEdge) -> Self {
        edge.0
    }
}
impl AsRef<Edge> for NlheEdge {
    fn as_ref(&self) -> &Edge {
        &self.0
    }
}
impl From<Odds> for NlheEdge {
    fn from(odds: Odds) -> Self {
        Self(Edge::from(odds))
    }
}
impl From<Action> for NlheEdge {
    fn from(action: Action) -> Self {
        Self(Edge::from(action))
    }
}
impl From<u64> for NlheEdge {
    fn from(value: u64) -> Self {
        Self(Edge::from(value))
    }
}
impl From<NlheEdge> for u64 {
    fn from(edge: NlheEdge) -> Self {
        u64::from(Edge::from(edge))
    }
}

impl std::fmt::Display for NlheEdge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", Edge::from(*self))
    }
}
