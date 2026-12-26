//! Game state augmented with frontier continuation choices.
use crate::*;
use mccfr::units::Utility;
use mccfr::*;

#[derive(Debug, Clone, Copy)]
pub struct DepthGame<G, const D: usize>
where
    G: CfrGame,
{
    inner: G,
    internal: G::T,
    leader: DepthSeat,
    phase: DepthPhase<D>,
}

impl<G, const D: usize> DepthGame<G, D>
where
    G: CfrGame,
{
    /// At frontiers the `walker` replies. Picks are simultaneous, so the order changes no
    /// strategy, but the other player samples its pick and leaves one row of payoffs to price.
    pub fn new(inner: G, internal: G::T, walker: G::T) -> Self {
        Self {
            inner,
            internal,
            leader: if walker == internal { DepthSeat::External } else { DepthSeat::Internal },
            phase: DepthPhase::Delegate,
        }
    }

    pub fn inner(&self) -> &G {
        &self.inner
    }

    pub fn phase(&self) -> &DepthPhase<D> {
        &self.phase
    }

    pub fn internal(&self) -> G::T {
        self.internal
    }

    pub fn leader(&self) -> DepthSeat {
        self.leader
    }

    fn player(&self, seat: DepthSeat) -> G::T {
        match seat {
            DepthSeat::Internal => self.internal(),
            DepthSeat::External => (0..G::T::players())
                .map(G::T::from)
                .find(|t| t != &self.internal())
                .expect("two-player game"),
        }
    }

    /// Whose pick this is, at a node of the frontier game.
    pub fn picker(&self) -> Option<DepthSeat> {
        match self.phase() {
            DepthPhase::Delegate => self.at_frontier().then(|| self.leader()),
            DepthPhase::Led(_) | DepthPhase::Staked(_) => Some(self.leader().other()),
            DepthPhase::Settled(_) => None,
        }
    }

    /// Prices the replies to the leader's pick.
    #[must_use]
    pub fn stake(self, payoffs: Payoffs<D>) -> Self {
        Self {
            phase: DepthPhase::Staked(payoffs),
            ..self
        }
    }

    /// True iff the base game awaits a deal or says it is one. The encoder grows no chance node,
    /// so every deal is a frontier: as a plain leaf, it would read the last actor's payoff.
    pub fn at_frontier(&self) -> bool {
        let turn = self.inner().turn();
        matches!(self.phase(), DepthPhase::Delegate)
            && !turn.is_terminal()
            && (turn.is_chance() || self.inner().is_frontier())
    }
}

impl<G, const D: usize> CfrGame for DepthGame<G, D>
where
    G: CfrGame,
{
    type E = DepthEdge<G::E, D>;
    type T = G::T;

    fn root() -> Self {
        unreachable!("DepthGame must be constructed via new() with an explicit internal player")
    }

    fn turn(&self) -> Self::T {
        match self.phase() {
            DepthPhase::Settled(_) => G::T::terminal(),
            _ => self
                .picker()
                .map_or_else(|| self.inner().turn(), |seat| self.player(seat)),
        }
    }

    fn apply(&self, edge: Self::E) -> Self {
        match (self.phase(), edge) {
            (DepthPhase::Delegate, DepthEdge::Game(e)) => Self {
                inner: self.inner().apply(e),
                ..*self
            },
            (DepthPhase::Delegate, DepthEdge::Pick(lead)) => Self {
                phase: DepthPhase::Led(lead),
                ..*self
            },
            (DepthPhase::Staked(payoffs), DepthEdge::Pick(reply)) => Self {
                phase: DepthPhase::Settled(payoffs.get(reply)),
                ..*self
            },
            _ => unreachable!("invalid frontier transition: {:?} + {:?}", self.phase(), edge),
        }
    }

    fn payoff(&self, turn: Self::T) -> Utility {
        match self.phase() {
            DepthPhase::Delegate => self.inner().payoff(turn),
            DepthPhase::Settled(value) if turn == self.internal() => *value,
            DepthPhase::Settled(value) => -value,
            _ => unreachable!("payoff called in unresolved phase"),
        }
    }

    fn depth(&self) -> usize {
        self.inner().depth()
    }

    fn is_frontier(&self) -> bool {
        self.at_frontier()
    }
}
