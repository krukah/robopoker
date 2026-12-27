use super::*;
use crate::*;
use mccfr::units::*;
use mccfr::*;

/// Two streets, in each of which every one of `P` players acts once.
#[derive(Debug, Clone, Copy, Default)]
pub struct MiniGame<const P: usize> {
    street: usize,
    actions: usize,
}

impl<const P: usize> CfrGame for MiniGame<P> {
    type E = MiniEdge;
    type T = MiniTurn<P>;

    fn turn(&self) -> Self::T {
        match (self.street(), self.actions()) {
            (2.., _) => MiniTurn::Terminal,
            (_, actions) if actions == P => MiniTurn::Chance,
            (_, actions) => MiniTurn::Seat(actions),
        }
    }

    fn apply(&self, _: Self::E) -> Self {
        if self.turn().is_chance() {
            Self {
                street: self.street() + 1,
                actions: 0,
            }
        } else {
            Self {
                street: self.street(),
                actions: self.actions() + 1,
            }
        }
    }

    fn payoff(&self, _: Self::T) -> Utility {
        0.0
    }

    fn deals(&self) -> impl Iterator<Item = Self::E> {
        std::iter::once(MiniEdge::Deal)
    }
}

impl<const P: usize> MiniGame<P> {
    pub fn street(&self) -> usize {
        self.street
    }

    pub fn actions(&self) -> usize {
        self.actions
    }

    /// Play up to the first horizon, walked by seat `walker`.
    pub fn horizon<const D: usize>(walker: usize) -> DepthGame<Self, D> {
        (0..P).fold(DepthGame::new(Self::default(), MiniTurn::Seat(walker), 0), |game, _| {
            game.apply(DepthEdge::Game(MiniEdge::Bet))
        })
    }
}
