use super::*;
use crate::*;
use mccfr::*;

pub struct ToyEncoder;

impl CfrSpec for ToyEncoder {
    type F = ToyInfo;
}

impl Encoding for ToyEncoder {
    fn public<P>(&self, game: &GameOf<Self>, _: P) -> PublicOf<Self>
    where
        P: IntoIterator<Item = EdgeOf<Self>>,
    {
        ToyInfo::from(*game)
    }

    fn secret(&self, _: &GameOf<Self>, _: TurnOf<Self>) -> SecretOf<Self> {}
}

impl ToyEncoder {
    /// The nested public half of where `path` leads, in a solve in which `line` was really played.
    pub fn label(line: &[NestEdge<ToyEdge, i32>], path: &[NestEdge<ToyEdge, i32>]) -> NestPublic<ToyInfo, i32> {
        let ref entry = ToyGame::entry(line);
        Nest::new(Self, entry).public(
            &path.iter().fold(entry.root(), |game, edge| game.apply(*edge)),
            path.iter().rev().copied().chain(entry.past().nearest()),
        )
    }
}
