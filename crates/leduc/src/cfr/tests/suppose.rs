use crate::*;
use mccfr::*;

type Blueprint = Tabular<LeducEncoder, FlooredRegret, LinearWeight, ExternalSampling, 1>;

/// Each hand is weighed by what its own holder did with it, on the board that was dealt.
#[test]
fn range_weighs_a_player_by_its_own_decisions() {
    let ref blueprint = Blueprint::default().solve(1 << 12);
    let root = LeducGame::root();
    let (hero, villain) = (LeducTurn::Player(0), LeducTurn::Player(1));
    let board = root
        .apply(LeducEdge::Raise)
        .apply(LeducEdge::Call)
        .stub()
        .next()
        .expect("a board");
    let line = Line::new(
        hero,
        root,
        [
            LeducEdge::Raise,
            LeducEdge::Call,
            LeducEdge::Deal(board),
            LeducEdge::Check,
        ],
    );
    let range = LeducEncoder
        .range(blueprint.profile(), &line, villain)
        .into_iter()
        .collect::<Vec<_>>();
    assert_eq!(range.len(), Card::ALL.len() - 2);
    for Scored(card, reach) in range {
        let facing = root.with_card(1, card).apply(LeducEdge::Raise);
        let info = LeducEncoder.encode(&facing, std::iter::empty());
        assert_ne!(card, board);
        assert_ne!(card, root.hole_card(0));
        assert_eq!(reach, blueprint.profile().averaged_policy(&info, &LeducEdge::Call));
    }
}

/// The hero's own cards rule nothing out for the villain, and a seat yet to act is uniform.
#[test]
fn the_hero_is_ranged_as_the_villain_sees_it() {
    let ref blueprint = Blueprint::default();
    let line = Line::new(LeducTurn::Player(1), LeducGame::root(), [LeducEdge::Raise]);
    let own = LeducEncoder.range(blueprint.profile(), &line, LeducTurn::Player(1));
    assert_eq!(own.into_iter().map(|Scored(_, reach)| reach).collect::<Vec<_>>(), [1.0; 6]);
    assert_eq!(LeducEncoder.candidates(&line, LeducTurn::Player(0)).count(), 5);
}

/// A diary speaks for the decisions it holds, and the blueprint for every other.
#[test]
fn a_diary_stands_in_for_the_blueprint() {
    let ref blueprint = Blueprint::default().solve(1 << 12);
    let hero = LeducTurn::Player(0);
    let ref line = Line::new(hero, LeducGame::root(), [LeducEdge::Check, LeducEdge::Raise, LeducEdge::Raise]);
    let diary =
        std::iter::once((0, Card::ALL.map(|card| Scored(card, 0.25)).into_iter().collect())).collect::<Diary<_>>();
    let odds = |turn, card| {
        LeducEncoder
            .odds(blueprint.profile(), line, turn, card)
            .map(|(_, odds)| odds)
    };
    diary
        .ranges(&LeducEncoder, blueprint.profile(), line)
        .for_each(|Range(turn, range)| {
            range.iter().for_each(|Scored(card, reach)| {
                let noted = if turn == hero { 0.25 } else { 1.0 };
                assert_eq!(reach, noted * odds(turn, card).skip(usize::from(turn == hero)).product::<f32>());
            });
        });
}
