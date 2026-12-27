use crate::*;
use petgraph::graph::DiGraph;
use petgraph::graph::NodeIndex;
use petgraph::visit::EdgeRef;
use std::ops::Not;

/// A `Copy` handle to a node in the game tree: just an index plus a borrow of
/// the graph, so it is cheap to pass around.
///
/// Also an `Iterator` walking *upward* to the root — see the impl below.
#[derive(Clone, Copy)]
pub struct Node<'tree, F>
where
    F: CfrInfo,
{
    index: NodeIndex,
    tree: &'tree Tree<F>,
}

impl<'tree, F> Node<'tree, F>
where
    F: CfrInfo,
{
    /// Creates a node handle from an index and its owning tree.
    pub fn from(index: NodeIndex, tree: &'tree Tree<F>) -> Self {
        Self { index, tree }
    }

    /// The petgraph index of this node.
    pub fn index(&self) -> NodeIndex {
        self.index
    }

    fn tree(&self) -> &'tree Tree<F> {
        self.tree
    }

    /// Reference to the underlying graph.
    pub fn graph(&self) -> &'tree DiGraph<Vertex<F>, EdgeOf<F>> {
        self.tree.graph()
    }

    /// Stable identity for the tree this node belongs to, assigned at construction (see
    /// [`Tree::new`]).
    pub fn seed(&self) -> usize {
        self.tree.id()
    }

    /// Unchecked access to node weight via the `raw_nodes` slice.
    #[allow(unsafe_code, reason = "unchecked index on the hot path; the bound holds by construction")]
    fn raw(&self) -> &'tree Vertex<F> {
        // SAFETY: a Node holds an index its own graph issued, and the tree never removes nodes.
        let petgraph::graph::Node { weight, .. } =
            unsafe { self.graph().raw_nodes().get_unchecked(self.index().index()) };
        weight
    }

    /// The game state at this node.
    pub fn game(&self) -> &'tree GameOf<F> {
        self.raw().game()
    }

    /// The information set identifier at this node.
    pub fn info(&self) -> &'tree F {
        self.raw().info()
    }

    /// Creates a node handle at a different index in the same tree.
    #[must_use]
    pub fn at(&self, index: NodeIndex) -> Node<'tree, F> {
        Self {
            index,
            tree: self.tree(),
        }
    }

    /// The step up from this node, if it is not the root.
    pub fn up(&self) -> Option<Ascent<EdgeOf<F>, Self>> {
        self.graph()
            .edges_directed(self.index(), petgraph::Direction::Incoming)
            .next()
            .map(|e| Ascent(*e.weight(), self.at(e.source())))
    }

    /// Parent node (None if this is the root).
    pub fn parent(&self) -> Option<Node<'tree, F>> {
        self.graph()
            .neighbors_directed(self.index(), petgraph::Direction::Incoming)
            .next()
            .map(|index| self.at(index))
    }

    /// The edge taken to reach this node from its parent.
    pub fn incoming(&self) -> Option<&'tree EdgeOf<F>> {
        self.graph()
            .first_edge(self.index(), petgraph::Direction::Incoming)
            .and_then(|edge| self.graph().edge_weight(edge))
    }

    /// The nodes one step down, newest first.
    pub fn children(&self) -> impl Iterator<Item = Child<'tree, F>> + use<'tree, F> {
        let node = *self;
        self.graph()
            .edges_directed(self.index(), petgraph::Direction::Outgoing)
            .map(move |e| Child(e.weight(), node.at(e.target())))
    }

    /// Find child by matching outgoing edge weight — no intermediate Vec.
    pub fn step(&self, edge: &EdgeOf<F>) -> Option<Node<'tree, F>> {
        self.graph()
            .edges_directed(self.index(), petgraph::Direction::Outgoing)
            .find(|e| e.weight() == edge)
            .map(|e| self.at(e.target()))
    }

    /// This node's children, unbuilt: what chance may deal, or else its info's menu, applied to its
    /// game on demand.
    pub fn branches(&self) -> Branches<GameOf<F>> {
        if self.game().turn().is_chance() {
            Branches::new(self.index(), *self.game(), self.game().deals())
        } else {
            Branches::new(self.index(), *self.game(), self.info().menu())
        }
    }

    /// Count of direct child nodes (no allocation).
    pub fn width(&self) -> usize {
        self.graph()
            .neighbors_directed(self.index(), petgraph::Direction::Outgoing)
            .count()
    }

    /// Actions taken since the last chance node.
    pub fn depth(&self) -> usize {
        self.into_iter()
            .take_while(|a| a.node().game().turn().is_chance().not())
            .count()
    }

    /// Upward walk yielding only decision points, skipping chance nodes. Dual of
    /// [`Encoding::choices`], which walks downward.
    pub fn decisions(self) -> impl Iterator<Item = Choice<F>> + 'tree
    where
        TurnOf<F>: 'tree,
    {
        self.into_iter()
            .filter(|a| !a.node().game().turn().is_chance())
            .map(|Ascent(e, p)| Choice::new(*p.game(), *p.info(), e))
    }
}

/// Recurses upward through the tree, yielding an [`Ascent`]: the edge just
/// traversed in reverse plus the parent now arrived at.
///
/// Leaf-to-root direction is encoded in the item type, so consumers wanting a
/// root-to-leaf [`Descent`] sequence must collect + reverse rather than
/// silently flipping pairs in place.
#[allow(
    clippy::copy_iterator,
    reason = "a Node is a cursor: iterating a copy walks it rootward and leaves the original put"
)]
impl<F> Iterator for Node<'_, F>
where
    F: CfrInfo,
{
    type Item = Ascent<EdgeOf<F>, Self>;

    fn next(&mut self) -> Option<Self::Item> {
        self.up().inspect(|Ascent(_, parent)| *self = *parent)
    }
}

/// Renders a Node as its Info plus its location in the tree.
impl<F> std::fmt::Debug for Node<'_, F>
where
    F: CfrInfo,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?} ({}/{})", self.info(), self.index().index(), self.graph().node_count())
    }
}

/// Compares indices only — assumes both Nodes belong to the same tree.
impl<F> PartialEq for Node<'_, F>
where
    F: CfrInfo,
{
    fn eq(&self, other: &Self) -> bool {
        self.index() == other.index()
    }
}

impl<F> Eq for Node<'_, F> where F: CfrInfo {}
