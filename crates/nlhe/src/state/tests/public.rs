use super::super::public::*;
use super::super::*;
use kicker::*;
use mccfr::*;

#[test]
fn aggression_counts_from_path() {
    let subgame = [Edge::Check, Edge::Raise(Odds::new(1, 2)), Edge::Raise(Odds::new(1, 1))]
        .into_iter()
        .collect::<Subgame>();
    let choices = Path::default();
    let public = NlhePublic::new(subgame, choices, Field::default());
    assert_eq!(public.aggression(), 2);
}

#[test]
fn history_returns_subgame_edges() {
    let subgame = [Edge::Check, Edge::Raise(Odds::new(1, 2))]
        .into_iter()
        .collect::<Subgame>();
    let choices = Path::default();
    let public = NlhePublic::new(subgame, choices, Field::default());
    let history = public.subgame().into_iter().collect::<Vec<_>>();
    assert_eq!(history.len(), 2);
    assert_eq!(history[0], Edge::Check);
    assert_eq!(history[1], Edge::Raise(Odds::new(1, 2)));
}

#[test]
fn at_keeps_the_street_as_the_subgame() {
    let witness = Witness::from(deuce::Street::Rive);
    let past = witness.history();
    let split = past.iter().rposition(Edge::is_chance).map_or(0, |i| i + 1);
    let public =
        NlhePublic::<Verbatim>::at(&NlheGame::from(witness.head()), past.iter().rev().copied().map(NlheEdge::from));
    assert!(public.subgame().eq(past[split..].iter().copied()));
    assert_eq!(public.hindsight(), Verbatim::recall(0, past.iter().rev().copied()));
}

#[test]
fn choices_returns_stored_choices() {
    let subgame = Subgame::default();
    let choices = [Edge::Fold, Edge::Call, Edge::Shove].into_iter().collect::<Path>();
    let public = NlhePublic::new(subgame, choices, Field::default());
    assert_eq!(public.menu().count(), 3);
}

#[test]
fn path_returns_subgame() {
    let subgame = [Edge::Check, Edge::Check].into_iter().collect::<Subgame>();
    let choices = Path::default();
    let public = NlhePublic::new(subgame, choices, Field::default());
    assert_eq!(public.subgame(), subgame);
}
