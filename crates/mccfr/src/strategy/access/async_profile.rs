use crate::units::*;
use crate::*;
use monge::Density;

/// Async variant of [`Solution`] for database-backed or parallel training.
///
/// CFR is identical whether data lives in memory or a database — only access differs. So in-
/// memory profiles get this trait free via the blanket impl below, while DB-backed workers
/// implement it directly with real async I/O.
#[async_trait::async_trait]
pub trait AsyncProfile: CfrSpec + Send + Sync {
    /// Current traversing player.
    fn traverser(&self) -> TurnOf<Self>;
    /// Current training iteration.
    fn iteration(&self) -> usize;
    fn temperature(&self) -> Entropy {
        SamplingHyperParams::get().temperature()
    }

    fn smoothing(&self) -> Energy {
        SamplingHyperParams::get().smoothing()
    }

    /// Exploration floor.
    fn curiosity(&self) -> Probability {
        SamplingHyperParams::get().curiosity()
    }

    /// Current iteration strategy via regret matching.
    async fn policy(&self, info: &InfoOf<Self>) -> Over<EdgeOf<Self>, Policy>;
    /// Exploration-adjusted sampling distribution.
    async fn sample(&self, info: &InfoOf<Self>) -> Over<EdgeOf<Self>, Policy>;
    /// Historical average strategy (Nash approximation).
    async fn advice(&self, info: &InfoOf<Self>) -> Over<EdgeOf<Self>, Policy>;
    /// Fused cfactual/sampling reach in one upward pass, batch-fetching
    /// policies and samples via `join_all` before folding both products.
    async fn ancestor_reach(&self, root: &Node<'_, Self::F>) -> Utility {
        let path = root
            .decisions()
            .filter(|choice| choice.turn() != self.traverser())
            .collect::<Vec<_>>();
        futures::future::join_all(path.iter().map(|choice| async move {
            futures::future::join(self.policy(choice.info()), self.sample(choice.info())).await
        }))
        .await
        .into_iter()
        .zip(&path)
        .fold(Reach::default(), |reach, ((policy, sample), choice)| {
            reach.step(policy.density(choice.edge()), sample.density(choice.edge()))
        })
        .ratio()
    }

    /// Recursive DFS accumulating reach during descent. Fetches policy (+ sample
    /// if non-walker) once per internal node, then `.density(edge)` per child.
    async fn recursed_value(&self, root: &Node<'_, Self::F>, node: &Node<'_, Self::F>, reach: Reach) -> Utility {
        if node.width() == 0 {
            return reach.ratio() * node.game().payoff(root.game().turn());
        }
        let chance = node.game().turn() == <TurnOf<Self>>::chance();
        let walker = node.game().turn() == self.traverser();
        let policy = if chance { None } else { Some(self.policy(node.info()).await) };
        let sample = if !chance && !walker { Some(self.sample(node.info()).await) } else { None };
        let mut total = 0.0;
        for Child(edge, ref child) in node.children() {
            let reach = reach.step(
                policy.as_ref().map_or(1.0, |p| p.density(edge)),
                sample.as_ref().map_or(1.0, |q| q.density(edge)),
            );
            total += self.recursed_value(root, child, reach).await;
        }
        total
    }

    /// Fused regret + EV per infoset: one `ancestor_reach` and one policy fetch
    /// per root, then `recursed_value` per edge — no second tree traversal.
    async fn dfs(&self, infoset: &InfoSet<Self::F>) -> Gains<EdgeOf<Self>> {
        let mut gains = Gains::default();
        for ref root in infoset.span() {
            let reach = self.ancestor_reach(root).await;
            let policy = self.policy(root.info()).await;
            let mut values = Over::default();
            for Child(edge, ref child) in root.children() {
                values.accumulate(*edge, reach * self.recursed_value(root, child, Reach::default()).await);
            }
            let payoff = values.iter().map(|Scored(e, v)| policy.density(e) * v).sum::<Utility>();
            gains = gains.learn(values, payoff);
        }
        gains
    }

    async fn policy_vector(&self, infoset: &InfoSet<Self::F>) -> Over<EdgeOf<Self>, Policy> {
        self.policy(&infoset.info()).await
    }
}

/// Blanket [`AsyncProfile`] for all [`Solution`] types: every method delegates
/// to its synchronous counterpart, so in-memory profiles work in async contexts.
#[async_trait::async_trait]
impl<P> AsyncProfile for P
where
    P: Solution + Send + Sync,
{
    fn traverser(&self) -> TurnOf<Self> {
        Clock::walker(self)
    }

    fn iteration(&self) -> usize {
        Profile::t(self)
    }

    fn temperature(&self) -> Entropy {
        Clock::temperature(self)
    }

    fn smoothing(&self) -> Energy {
        Clock::smoothing(self)
    }

    fn curiosity(&self) -> Probability {
        Clock::curiosity(self)
    }

    async fn policy(&self, info: &InfoOf<Self>) -> Over<EdgeOf<Self>, Policy> {
        self.iterated_strategy(info)
    }

    async fn sample(&self, info: &InfoOf<Self>) -> Over<EdgeOf<Self>, Policy> {
        self.sampling_strategy(info)
    }

    async fn advice(&self, info: &InfoOf<Self>) -> Over<EdgeOf<Self>, Policy> {
        self.averaged_strategy(info)
    }

    async fn ancestor_reach(&self, root: &Node<'_, Self::F>) -> Utility {
        Flow::ancestor_reach(self, root)
    }

    async fn recursed_value(&self, root: &Node<'_, Self::F>, node: &Node<'_, Self::F>, reach: Reach) -> Utility {
        Flow::recursed_value(self, root, node, reach)
    }

    async fn dfs(&self, infoset: &InfoSet<Self::F>) -> Gains<EdgeOf<Self>> {
        Flow::dfs(self, infoset)
    }

    async fn policy_vector(&self, infoset: &InfoSet<Self::F>) -> Over<EdgeOf<Self>, Policy> {
        Flow::policy_vector(self, infoset)
    }
}
