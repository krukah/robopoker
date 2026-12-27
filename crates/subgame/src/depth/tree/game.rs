use crate::*;
use mccfr::units::Utility;
use mccfr::*;

/// A game cut off at a horizon, where every player picks the continuation it will follow. It goes
/// through the deals it has `left` and stops at the next, or sooner if the game says so.
///
/// Picks are made at once, so their order changes no strategy. The walker goes last because the
/// others then sample theirs, which leaves one row of payoffs to price, all of them the walker's.
#[derive(Debug, Clone, Copy)]
pub struct DepthGame<G, const D: usize>
where
    G: CfrGame,
{
    inner: G,
    walker: G::T,
    left: usize,
    phase: DepthPhase<D>,
}

impl<G, const D: usize> DepthGame<G, D>
where
    G: CfrGame,
{
    pub fn new(inner: G, walker: G::T, left: usize) -> Self {
        Self {
            inner,
            walker,
            left,
            phase: DepthPhase::Play,
        }
    }

    pub fn inner(&self) -> &G {
        &self.inner
    }

    pub fn walker(&self) -> G::T {
        self.walker
    }

    pub fn phase(&self) -> &DepthPhase<D> {
        &self.phase
    }

    /// The seat picking here, at a node past the horizon.
    pub fn picker(&self) -> Option<usize> {
        match self.phase() {
            DepthPhase::Staked(_) => Some(self.seat(G::T::players() - 1)),
            _ => self.picked().map(|picked| self.seat(picked)),
        }
    }

    /// True once everyone but the walker has picked, and its replies want pricing.
    pub fn awaits_reply(&self) -> bool {
        self.picked() == Some(G::T::players() - 1)
    }

    /// Prices the walker's replies.
    #[must_use]
    pub fn stake(self, payoffs: Payoffs<D>) -> Self {
        Self {
            phase: DepthPhase::Staked(payoffs),
            ..self
        }
    }

    fn left(&self) -> usize {
        self.left
    }

    /// How many players have picked, once the picking has begun and until the walker's is priced.
    fn picked(&self) -> Option<usize> {
        match self.phase() {
            DepthPhase::Play => self.is_frontier().then_some(0),
            DepthPhase::Led(picked) => Some(*picked),
            DepthPhase::Staked(_) | DepthPhase::Settled(_) => None,
        }
    }

    /// The seat that picks after `picked` others.
    fn seat(&self, picked: usize) -> usize {
        let walks = |seat: &usize| G::T::from(*seat) == self.walker();
        (0..G::T::players())
            .filter(|seat| !walks(seat))
            .chain((0..G::T::players()).filter(walks))
            .nth(picked)
            .expect("someone is left to pick")
    }
}

impl<G, const D: usize> CfrGame for DepthGame<G, D>
where
    G: CfrGame,
{
    type E = DepthEdge<G::E, D>;
    type T = G::T;

    fn turn(&self) -> Self::T {
        match self.phase() {
            DepthPhase::Settled(_) => G::T::terminal(),
            _ => self.picker().map_or_else(|| self.inner().turn(), G::T::from),
        }
    }

    fn apply(&self, edge: Self::E) -> Self {
        match (self.phase(), edge) {
            (DepthPhase::Play, DepthEdge::Game(e)) => Self {
                inner: self.inner().apply(e),
                left: self.left() - usize::from(self.inner().turn().is_chance()),
                ..*self
            },
            (DepthPhase::Play, DepthEdge::Pick(_)) => Self {
                phase: DepthPhase::Led(1),
                ..*self
            },
            (DepthPhase::Led(picked), DepthEdge::Pick(_)) => Self {
                phase: DepthPhase::Led(picked + 1),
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
            DepthPhase::Play => self.inner().payoff(turn),
            DepthPhase::Settled(value) if turn == self.walker() => *value,
            _ => unreachable!("a horizon is priced for the walker alone, once all have picked"),
        }
    }

    fn deals(&self) -> impl Iterator<Item = Self::E> {
        self.inner().deals().map(DepthEdge::Game)
    }

    fn is_frontier(&self) -> bool {
        let turn = self.inner().turn();
        matches!(self.phase(), DepthPhase::Play)
            && !turn.is_terminal()
            && (turn.is_chance() && self.left() == 0 || self.inner().is_frontier())
    }
}
