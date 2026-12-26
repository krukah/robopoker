use super::*;
use kicker::*;
use mccfr::*;
use std::collections::HashSet;

/// The public keys each lookback can reach, per street, at 100BB heads-up. Times a street's
/// buckets, that bounds its info sets.
#[derive(Default)]
pub struct Keyspace {
    street: [HashSet<NlhePublic<Myopic>>; 4],
    initiative: [HashSet<NlhePublic<Initiative>>; 4],
    summary: [HashSet<NlhePublic<Gist>>; 4],
    full: [HashSet<NlhePublic<Verbatim>>; 4],
}

impl Keyspace {
    /// Walks the whole tree under the active regime, as training does: every edge of every
    /// node's menu, keyed off the path of edges, so two edges that land on the same chips stay
    /// two keys. The deal is irrelevant, since no key reads the cards.
    pub fn walk() -> Self {
        let mut keys = Self::default();
        let mut stack = vec![(NlheGame::root(), Vec::<NlheEdge>::new())];
        while let Some((game, path)) = stack.pop() {
            match game.turn().into() {
                Turn::Terminal => {}
                Turn::Chance => {
                    let draw = NlheEdge::from(Edge::Draw);
                    stack.push((game.apply(draw), path.iter().copied().chain(std::iter::once(draw)).collect()));
                }
                Turn::Choice(_) => {
                    keys.visit(&game, &path);
                    NlhePublic::<Myopic>::at(&game, path.iter().rev().copied())
                        .menu()
                        .for_each(|edge| {
                            stack.push((game.apply(edge), path.iter().copied().chain(std::iter::once(edge)).collect()));
                        });
                }
            }
        }
        keys
    }

    fn visit(&mut self, game: &NlheGame, path: &[NlheEdge]) {
        let Self {
            street,
            initiative,
            summary,
            full,
        } = self;
        let index = game.street() as usize;
        let past = || path.iter().rev().copied();
        street[index].insert(NlhePublic::at(game, past()));
        initiative[index].insert(NlhePublic::at(game, past()));
        summary[index].insert(NlhePublic::at(game, past()));
        full[index].insert(NlhePublic::at(game, past()));
    }

    /// `(lookback, keys per street, info-set bound)`, one row per lookback.
    pub fn rows(&self) -> [(&'static str, [usize; 4], usize); 4] {
        let Self {
            street,
            initiative,
            summary,
            full,
        } = self;
        [
            ("street", street.each_ref().map(HashSet::len)),
            ("initiative", initiative.each_ref().map(HashSet::len)),
            ("summary", summary.each_ref().map(HashSet::len)),
            ("full", full.each_ref().map(HashSet::len)),
        ]
        .map(|(name, keys)| (name, keys, Keyspace::bound(keys)))
    }

    /// Keys times buckets, summed over streets.
    fn bound(keys: [usize; 4]) -> usize {
        deuce::Street::all()
            .iter()
            .zip(keys)
            .map(|(street, n)| street.n_abstractions() * n)
            .sum()
    }
}
