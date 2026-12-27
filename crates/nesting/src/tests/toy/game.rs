use super::*;
use crate::*;
use mccfr::units::*;
use mccfr::*;
use subgame::*;

/// A pot that is over once it reaches a hundred.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToyGame {
    pot: i32,
}

impl Default for ToyGame {
    fn default() -> Self {
        Self { pot: 1 }
    }
}

impl CfrGame for ToyGame {
    type E = ToyEdge;
    type T = ToyTurn;

    fn turn(&self) -> Self::T {
        if self.pot() < 100 { ToyTurn::P0 } else { ToyTurn::Terminal }
    }

    fn apply(&self, edge: Self::E) -> Self {
        Self {
            pot: self.pot() + i32::from(matches!(edge, ToyEdge::Bet)),
        }
    }

    fn payoff(&self, _: Self::T) -> Utility {
        0.0
    }
}

impl Augmentable for ToyGame {
    type Off = i32;

    fn augment(&self, off: Self::Off) -> Self {
        Self { pot: self.pot() + off }
    }

    fn standin(_: Self::Off) -> Self::E {
        ToyEdge::Bet
    }

    fn near(off: Self::Off) -> bool {
        off == 2
    }
}

impl ToyGame {
    pub fn pot(self) -> i32 {
        self.pot
    }

    /// The way into a solve in which `line` was really played.
    pub fn entry(line: &[NestEdge<ToyEdge, i32>]) -> Entry<NestGame<Self>> {
        NestGame::entry(
            &std::iter::once(Descent(ToyTurn::P0, ToyEdge::Check)).collect(),
            Line::new(ToyTurn::P0, NestGame::from(Twin::from(Self::default())), line.iter().copied()),
        )
    }
}
