use super::super::info::*;
use super::super::*;
use deuce::*;
use kicker::*;
use mccfr::*;
use pokerkit::Arbitrary;

#[test]
fn count_matches_choices() {
    (0..1 << 8)
        .map(|_| NlheInfo::random())
        .for_each(|info| assert_eq!(info.public().count(), CfrInfo::menu(&info).count(), "{info}"));
}

#[test]
fn consistent_edge_collection_flop() {
    let game = Game::root();
    let game = game.apply(Action::Call(1));
    let game = game.apply(Action::Check);
    let flop = game.deck().deal(Street::Pref, &mut rand::rng());
    let game = game.apply(Action::Draw(flop));
    assert_eq!(game.street(), Street::Flop);
    let depth = 0;
    let learned = game
        .choices(depth)
        .into_iter()
        .map(NlheEdge::from)
        .collect::<Vec<NlheEdge>>();
    for amount in game.to_raise()..game.to_shove() {
        let action = Action::Raise(amount);
        if game.is_allowed(&action) {
            let edge = NlheEdge::from(game.approximate(action, depth));
            assert!(learned.contains(&edge), "Raise({amount}) -> {edge:?} not in trained edges for flop depth={depth}");
        }
    }
}

#[test]
fn consistent_edge_collection_turn() {
    let game = Game::root();
    let game = game.apply(Action::Call(1));
    let game = game.apply(Action::Check);
    let flop = game.deck().deal(Street::Pref, &mut rand::rng());
    let game = game.apply(Action::Draw(flop));
    let game = game.apply(Action::Check);
    let game = game.apply(Action::Check);
    let turn = game.deck().deal(Street::Flop, &mut rand::rng());
    let game = game.apply(Action::Draw(turn));
    assert_eq!(game.street(), Street::Turn);
    let depth = 0;
    let trained = game
        .choices(depth)
        .into_iter()
        .map(NlheEdge::from)
        .collect::<Vec<NlheEdge>>();
    for amount in game.to_raise()..game.to_shove() {
        let action = Action::Raise(amount);
        let edge = NlheEdge::from(game.approximate(action, depth));
        assert!(trained.contains(&edge), "Raise({amount}) -> {edge:?} not in trained edges for turn depth={depth}");
    }
}

#[test]
fn consistent_aggression_calculation() {
    let path1: Path = [
        Edge::Draw,
        Edge::Raise(Odds::new(1, 1)),
        Edge::Call,
        Edge::Draw,
        Edge::Check,
        Edge::Raise(Odds::new(1, 2)),
        Edge::Shove,
    ]
    .into_iter()
    .collect();
    assert_eq!(2, path1.aggression());
    let path2: Path = [Edge::Raise(Odds::new(1, 1)), Edge::Raise(Odds::new(1, 2)), Edge::Shove]
        .into_iter()
        .collect();
    assert_eq!(3, path2.aggression());
    let path3: Path = [
        Edge::Check, //
        Edge::Call,
        Edge::Check,
    ]
    .into_iter()
    .collect();
    assert_eq!(0, path3.aggression());
}

#[test]
fn roundtrip_string_serialization() {
    let info = NlheInfo::random();
    let deserialized = NlheInfo::from((
        Subgame::from(info.subgame().words()),
        Abstraction::from(i16::from(info.bucket())),
        Path::from(i64::from(info.choices())),
        Field::from(i32::from(info.field())),
    ));
    assert_eq!(info.subgame(), deserialized.subgame());
    assert_eq!(info.street(), deserialized.street());
    assert_eq!(info.bucket(), deserialized.bucket());
    assert_eq!(info.choices(), deserialized.choices());
    assert_eq!(info.field(), deserialized.field());
}

#[test]
fn roundtrip_approximate_actionize() {
    let depth = 0;
    let game = Game::root();
    for a1 in game.legal() {
        let e1 = NlheEdge::from(game.approximate(a1, depth));
        let a2 = game.actionize(Edge::from(e1));
        let e2 = NlheEdge::from(game.approximate(a2, depth));
        assert_eq!(e1, e2, "Roundtrip failed: {a1:?} -> {e1:?} -> {a2:?} -> {e2:?}");
    }
}

#[test]
fn raises_into_edges() {
    let game = Game::root();
    let depth = 0;
    let trained = game
        .choices(depth)
        .into_iter()
        .map(NlheEdge::from)
        .collect::<std::collections::HashSet<NlheEdge>>();
    for amount in game.to_raise()..game.to_shove() {
        let raise = Action::Raise(amount);
        let edge = NlheEdge::from(game.approximate(raise, depth));
        assert!(trained.contains(&edge), "amount={amount} edge={edge:?}");
    }
}

#[test]
fn from_path_filters_to_current_street() {
    let recall = Witness::from((Turn::Choice(0), Arrangement::from(Street::Flop)))
        .push(Action::Call(1))
        .push(Action::Check)
        .push(Action::Raise(3))
        .push(Action::Raise(9))
        .push(Action::Call(6));
    let abs = Abstraction::random();
    let info = NlheInfo::from((recall.subgame(), abs, recall.choices(), recall.head().field()));
    let current = recall
        .subgame()
        .into_iter()
        .rev()
        .take_while(kicker::Edge::is_choice)
        .collect::<Subgame>()
        .rev()
        .collect::<Subgame>();
    assert_eq!(info.subgame(), current);
}

#[test]
fn choices_from_live_recall_state() {
    // Build a recall with arbitrary (potentially off-grid) actions.
    let recall = Witness::from((Turn::Choice(0), Arrangement::from(Street::Flop)))
        .push(Action::Call(1))
        .push(Action::Check)
        .push(Action::Raise(7));
    // NlheInfo::from should use recall.head().choices(...), not a
    // canonical edge-replay. See the doc comment on the impl.
    let live_choices = recall.head().choices(recall.subgame().aggression());
    let abs = Abstraction::from(Street::Flop);
    let info = NlheInfo::<Myopic>::from((&recall, abs));
    assert_eq!(info.choices(), live_choices, "info should reflect live recall state");
}
