use super::super::encoder::*;
use super::super::*;
use deuce::*;
use kicker::*;
use mccfr::*;
use subgame::*;

impl NlheEncoder {
    /// Minimal encoder: `encode` only looks up the game's own observation,
    /// so one entry suffices.
    fn minimal(game: &NlheGame) -> Self {
        Self(
            std::iter::once((Isomorphism::from(game.sweat()), Abstraction::default())).collect(),
            std::marker::PhantomData,
        )
    }
}

/// The regression that killed every `world` variant of the 2026-09-07 slumbot run: a solver
/// tree that crosses chance nodes fed `encode` a multi-street edge list, which raw
#[test]
fn encode_survives_a_path_longer_than_subgame_capacity() {
    let street = || {
        [Edge::Check, Edge::Call]
            .into_iter()
            .chain(std::iter::once(Edge::Draw))
            .map(NlheEdge::from)
    };
    let past = std::iter::repeat_with(street).take(8).flatten().collect::<Vec<_>>();
    assert!(past.len() > Subgame::CAPACITY, "fixture must exceed capacity");
    let game = NlheGame::root();
    let info = NlheEncoder::minimal(&game).encode(&game, past.into_iter().rev());
    assert_eq!(Vec::<Edge>::from(info.subgame()).len(), 0, "trailing Draw resets the street");
}

/// The emitted key holds one street. Invariant, not a regression: it
/// held before this change too, via `NlheInfo::from`'s trim.
#[test]
fn encode_resets_the_subgame_at_every_chance_edge() {
    let past = [Edge::Check, Edge::Call, Edge::Draw, Edge::Check]
        .into_iter()
        .map(NlheEdge::from)
        .collect::<Vec<_>>();
    let game = NlheGame::root();
    let info = NlheEncoder::minimal(&game).encode(&game, past.into_iter().rev());
    assert_eq!(Vec::<Edge>::from(info.subgame()), vec![Edge::Check], "only the post-Draw street survives");
}

/// A call that closes the street, or an all-in, awaits a deal with the old board still out.
#[test]
fn a_street_closing_call_is_a_frontier() {
    let closed = [Edge::Call, Edge::Check]
        .into_iter()
        .map(NlheEdge::from)
        .fold(NlheGame::root(), |game, edge| game.apply(edge));
    assert!(DepthGame::<_, 4>::new(closed, NlheTurn::from(0), NlheTurn::from(0)).at_frontier());
}

/// Within one street the key is the full action sequence, unchanged.
#[test]
fn encode_keeps_a_single_street_intact() {
    let past = [Edge::Check, Edge::Call]
        .into_iter()
        .map(NlheEdge::from)
        .collect::<Vec<_>>();
    let game = NlheGame::root();
    let info = NlheEncoder::minimal(&game).encode(&game, past.into_iter().rev());
    assert_eq!(Vec::<Edge>::from(info.subgame()), vec![Edge::Check, Edge::Call]);
}
