use crate::*;
use mccfr::*;
use subgame::*;

/// An abstraction that takes a queen for a king, as an encoder and as the lens that reads it back.
#[derive(Default)]
pub struct Blur;

impl Blur {
    fn rank(rank: Rank) -> Rank {
        match rank {
            Rank::Q => Rank::K,
            _ => rank,
        }
    }
}

impl CfrSpec for Blur {
    type F = LeducInfo;
}

impl Encoding for Blur {
    fn public<P>(&self, game: &LeducGame, past: P) -> LeducPublic
    where
        P: IntoIterator<Item = LeducEdge>,
    {
        LeducEncoder.public(game, past)
    }

    fn secret(&self, game: &LeducGame, turn: LeducTurn) -> Rank {
        Self::rank(LeducEncoder.secret(game, turn))
    }
}

impl Lens for Blur {
    type Outer = LeducInfo;
    type Inner = LeducInfo;

    fn info(info: LeducInfo) -> LeducInfo {
        LeducInfo::join(info.public(), Self::rank(info.secret()))
    }

    fn edge(edge: LeducEdge) -> Option<LeducEdge> {
        Some(edge)
    }
}
