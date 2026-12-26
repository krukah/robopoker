use super::super::*;
use deuce::*;
use kicker::*;
use mccfr::*;

/// Another hand changes nothing else about the line, least of all which cards were the flop.
#[test]
fn supposing_a_hand_keeps_the_board_as_dealt() {
    (0..1 << 6).map(|_| Witness::from(Street::Rive)).for_each(|ref line| {
        let encoder = NlheEncoder::<Myopic>::default();
        let boards = line
            .walk()
            .map(|step| Hand::from(step.game().board()))
            .collect::<Vec<_>>();
        [NlheTurn::narrator(line), NlheTurn::opponent(line)]
            .into_iter()
            .for_each(|turn| {
                let hand = encoder.candidates(line, turn).next().expect("a hand");
                let told = encoder
                    .suppose(line, turn, hand)
                    .map(|Played(game, _)| Game::from(game))
                    .inspect(|game| assert_eq!(game.seats()[Turn::from(turn).position()].cards(), hand))
                    .map(|game| Hand::from(game.board()))
                    .collect::<Vec<_>>();
                assert_eq!(told, boards);
            });
    });
}

/// A bet reads as one edge whoever is supposed to hold what: the one the blueprint is keyed by.
#[test]
fn supposing_a_hand_keeps_how_the_bets_read() {
    (0..1 << 6).map(|_| Witness::from(Street::Rive)).for_each(|ref line| {
        let encoder = NlheEncoder::<Myopic>::default();
        [NlheTurn::narrator(line), NlheTurn::opponent(line)]
            .into_iter()
            .flat_map(|turn| encoder.candidates(line, turn).step_by(97).map(move |hand| (turn, hand)))
            .for_each(|(turn, hand)| {
                assert_eq!(
                    encoder
                        .suppose(line, turn, hand)
                        .map(|Played(_, edge)| Edge::from(edge))
                        .collect::<Vec<_>>(),
                    line.history()
                );
            });
    });
}

/// The narrator's own cards are gone from the other seat's range, not from its own.
#[test]
fn only_the_other_seat_is_blocked_by_the_narrator() {
    let line = Witness::from((Turn::Choice(0), Observation::from(Street::Pref), vec![Action::Call(1)]));
    let count = |turn| NlheEncoder::<Myopic>::default().candidates(&line, turn).count();
    assert_eq!(count(NlheTurn::narrator(&line)), 1326);
    assert_eq!(count(NlheTurn::opponent(&line)), 1225);
}
