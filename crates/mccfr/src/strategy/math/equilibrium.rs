use crate::units::*;
use crate::*;
use monge::Density;

impl<T> Equilibrium for T where T: Profile {}

/// Read-only queries over the averaged (historical weighted) strategy: Nash
/// approximation, frontier evaluation, best-response analysis.
pub trait Equilibrium: Profile {
    /// Historical average probability of a single edge.
    fn averaged_policy(&self, info: &InfoOf<Self>, edge: &EdgeOf<Self>) -> Probability {
        self.averaged_strategy(info).density(edge)
    }

    /// Distance from Nash: `(BR(P1) + BR(P2)) / 2` for two-player zero-sum,
    /// where `BR(Pi)` is i's best-response utility against the opponent's fixed
    /// average strategy. Zero at equilibrium.
    fn exploitability(&self, tree: Tree<Self::F>) -> Utility {
        let ref sets = tree.partition();
        let ref root = sets
            .values()
            .next()
            .expect("partition")
            .tree()
            .at(petgraph::graph::NodeIndex::new(0));
        (0..<TurnOf<Self>>::players())
            .map(<TurnOf<Self>>::from)
            .map(|hero| self.response_payoff(root, hero, sets, &mut FxHashMap::default()))
            .sum::<Utility>()
            / <TurnOf<Self>>::players() as Utility
    }

    /// Expected value at an infoset, to stand in for the tree below it. `payoff` is already an
    /// incremental (Welford) mean, so it needs no division by visits. EV is a property of the
    /// infoset, not the edge; it lives on the edge because regret, weight and visits already do.
    fn frontier_payoff(&self, info: &InfoOf<Self>) -> Utility {
        let edge = &info
            .menu()
            .next()
            .expect("has actions, all of which have the same EV! next is good enough");
        self.cum_payoff(info, edge)
    }

    /// Leaf node value: payoff for terminals, V(I) otherwise. Training never visits a chance
    /// node's info, so one reads the nearest decision above it, past any consecutive deals.
    fn terminal_value(&self, node: &Node<Self::F>, hero: TurnOf<Self>) -> Utility {
        let turn = node.game().turn();
        if turn.is_terminal() {
            node.game().payoff(hero)
        } else if turn.is_chance() {
            node.clone()
                .find(|a| !a.node().game().turn().is_chance())
                .map(|a| a.node().info())
                .map(|info| self.frontier_payoff(info))
                .expect("chance node cannot be root of game")
        } else {
            self.frontier_payoff(node.info())
        }
    }

    /// Product of opponent strategy probabilities along the path to `node`.
    ///
    /// Walks **upward** via parent pointers, where [`Suppose::reach`] walks **downward** along a
    /// line and scores the one player instead of all the others.
    fn external_reach(&self, node: &Node<Self::F>, hero: TurnOf<Self>) -> Probability {
        node.decisions()
            .filter(|choice| choice.turn() != hero)
            .map(|choice| self.averaged_policy(choice.info(), choice.edge()))
            .product::<Probability>()
    }

    /// Expected value from `node` on to `hero`, who best responds while everyone else plays the
    /// average strategy. `best` fills with the responses as they are first needed.
    fn response_payoff(
        &self,
        node: &Node<Self::F>,
        hero: TurnOf<Self>,
        sets: &FxHashMap<InfoOf<Self>, InfoSet<Self::F>>,
        best: &mut FxHashMap<InfoOf<Self>, EdgeOf<Self>>,
    ) -> Utility {
        let n = node.width();
        let turn = node.game().turn();
        if n == 0 {
            self.terminal_value(node, hero)
        } else if turn == hero {
            let ref edge = self.response(node.info(), hero, sets, best);
            self.response_payoff(&node.step(edge).expect("tree holds the whole menu"), hero, sets, best)
        } else {
            node.children()
                .map(|Child(edge, ref child)| {
                    let value = self.response_payoff(child, hero, sets, best);
                    if turn.is_chance() {
                        value / n as Utility
                    } else {
                        value * self.averaged_policy(node.info(), edge)
                    }
                })
                .sum()
        }
    }

    /// The best action at an info set, by counterfactual value over all its nodes, so the response
    /// respects the information structure. Each action is worth what `hero`'s best play below it
    /// makes of it.
    fn response(
        &self,
        info: &InfoOf<Self>,
        hero: TurnOf<Self>,
        sets: &FxHashMap<InfoOf<Self>, InfoSet<Self::F>>,
        best: &mut FxHashMap<InfoOf<Self>, EdgeOf<Self>>,
    ) -> EdgeOf<Self> {
        best.get(info).copied().unwrap_or_else(|| {
            info.menu()
                .map(|edge| {
                    Scored(
                        edge,
                        sets[info]
                            .span()
                            .filter_map(|node| node.step(&edge))
                            .map(|ref child| {
                                self.external_reach(child, hero) * self.response_payoff(child, hero, sets, best)
                            })
                            .sum::<Utility>(),
                    )
                })
                .max_by(|Scored(_, a), Scored(_, b)| a.total_cmp(b))
                .map(|Scored(edge, _)| edge)
                .inspect(|edge| {
                    best.insert(*info, *edge);
                })
                .expect("info set has actions")
        })
    }
}
