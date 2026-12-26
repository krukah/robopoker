use crate::*;
use petgraph::graph::NodeIndex;

/// A sampled game tree for CFR traversal: a petgraph `DiGraph` whose vertices
/// are [`Vertex`]s and whose edges are labeled with actions.
///
/// Grown depth-first over a single training iteration, then `partition()`ed by
/// information set for regret computation.
pub struct Tree<F>
where
    F: CfrInfo,
{
    id: usize,
    graph: petgraph::graph::DiGraph<Vertex<F>, EdgeOf<F>>,
}

impl<F> Tree<F>
where
    F: CfrInfo,
{
    /// Construct an empty tree with the given batch-local identifier.
    ///
    /// [`Node::seed`] uses `id` to distinguish trees within a batch at the same
    /// epoch, so trees needing independent sampling must get distinct ids.
    /// [`Solver::batch`] passes the `par_iter` index; single-tree tests can pass
    /// anything.
    pub fn new(id: usize) -> Self {
        Self {
            id,
            graph: petgraph::graph::DiGraph::default(),
        }
    }

    /// Number of nodes in the tree.
    pub fn n(&self) -> usize {
        self.graph().node_count()
    }

    /// The tree's batch-local identifier (see [`Tree::new`]).
    pub fn id(&self) -> usize {
        self.id
    }

    /// get all Nodes in the Tree
    pub fn all(&self) -> impl Iterator<Item = Node<'_, F>> {
        self.graph().node_indices().map(|n| self.at(n))
    }

    /// Reference to the underlying petgraph `DiGraph`.
    pub fn graph(&self) -> &petgraph::graph::DiGraph<Vertex<F>, EdgeOf<F>> {
        &self.graph
    }

    fn graph_mut(&mut self) -> &mut petgraph::graph::DiGraph<Vertex<F>, EdgeOf<F>> {
        &mut self.graph
    }

    /// get a Node by index
    pub fn at(&self, index: petgraph::graph::NodeIndex) -> Node<'_, F> {
        Node::from(index, self)
    }

    /// seed a Tree by giving an (Info, Game) and getting a Node
    pub fn seed(&mut self, info: F, seed: GameOf<F>) -> Node<'_, F> {
        let seed = self.graph_mut().add_node(Vertex::new(seed, info));
        self.at(seed)
    }

    /// extend a Tree by giving a Leaf and getting a Node
    pub fn grow(&mut self, info: F, leaf: LeafOf<F>) -> Node<'_, F> {
        let tail = self.graph_mut().add_node(Vertex::new(leaf.game(), info));
        let edge = self.graph_mut().add_edge(leaf.parent(), tail, leaf.edge());
        debug_assert_eq!(edge.index(), tail.index() - 1);
        self.at(tail)
    }

    /// group non-leaf Nodes by Info into `InfoSets`
    pub fn partition(self) -> crate::FxHashMap<F, InfoSet<F>> {
        let mut info = crate::FxHashMap::with_capacity_and_hasher(self.n(), rustc_hash::FxBuildHasher);
        let tree = std::sync::Arc::new(self);
        for node in tree.all().filter(|n| n.width() > 0) {
            info.entry(*node.info())
                .or_insert_with(|| InfoSet::from(tree.clone()))
                .push(node.index());
        }
        info
    }

    /// display the Tree in a human-readable format
    /// be careful because it's really big and recursive
    fn show(&self, f: &mut std::fmt::Formatter, x: NodeIndex, prefix: &str) -> std::fmt::Result {
        if x == NodeIndex::new(0) {
            writeln!(f, "\nROOT   {:?}", self.at(x).info())?;
        }
        let children = self.at(x).children().collect::<Vec<_>>();
        for (i, Child(edge, node)) in children.into_iter().enumerate().rev() {
            let gaps = if i == 0 { "    " } else { "│   " };
            let stem = if i == 0 { "└" } else { "├" };
            writeln!(f, "{prefix}{stem}──{edge:?} → {:?}", node.info())?;
            self.show(f, node.index(), &format!("{prefix}{gaps}"))?;
        }
        Ok(())
    }
}

impl<F> std::fmt::Display for Tree<F>
where
    F: CfrInfo,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.show(f, NodeIndex::new(0), "")
    }
}
