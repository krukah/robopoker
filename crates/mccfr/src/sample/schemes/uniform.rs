use super::*;

/// Helpers shared across the sampling module.
pub(crate) struct Sampling;

impl Sampling {
    /// Uniformly sample one branch from available choices.
    pub fn randomly<P>(profile: &P, node: &Node<P::F>, branches: Branches<GameOf<P>>) -> Branches<GameOf<P>>
    where
        P: Flow,
    {
        use rand::Rng;
        debug_assert!(!branches.is_empty());
        let edge = branches.edges()[profile.rng(node).random_range(0..branches.len())];
        branches.only(edge)
    }

    /// Samples one branch in proportion to what `weigh` makes of its edge.
    pub fn weighted<P, W>(
        profile: &P,
        node: &Node<P::F>,
        branches: Branches<GameOf<P>>,
        weigh: W,
    ) -> Branches<GameOf<P>>
    where
        P: Flow,
        W: Fn(&EdgeOf<P>) -> crate::units::Probability,
    {
        let edge = branches
            .edges()
            .iter()
            .map(|edge| Scored(*edge, weigh(edge)))
            .draw(&mut profile.rng(node))
            .expect("at least one policy > 0");
        branches.only(edge)
    }
}
