use super::*;
use deuce::Card;
use deuce::Hole;
use kicker::*;
use mccfr::Posterior;
use nlhe::Runout;
use pokerkit::Bot;

/// A note on raising the flop with a pair of tens.
struct Note;

impl Note {
    /// The first seat's view of a flop it called a raise to see, after `bets`.
    fn flop(hole: &str, bets: &[Action]) -> Witness {
        let open = Game::root().actionize(Edge::Open(3));
        let call = Game::root().apply(open).actionize(Edge::Call);
        Witness::try_arrange(
            Turn::Choice(0),
            Arrangement::from(Card::parse(&[hole, "8c5dTc"].concat()).expect("cards")),
            [&[open, call], bets].concat(),
        )
        .expect("a legal line")
    }

    fn outlives(hole: &str, bets: &[Action]) -> bool {
        let spot = Self::flop("ThTd", &[Action::Check]);
        let ref hand = Hole::from(spot.seen());
        let decisions = spot.plays().count();
        let ref mut notes = Notes::default();
        notes.jot(spot, Action::Raise(7), Posterior::default().add(*hand, 0.5));
        notes.follow(&Self::flop(hole, bets));
        notes.diary().reach(decisions, hand) == Some(0.5)
    }
}

/// A note is good for as long as the hand goes on from what it says was done.
#[test]
fn notes_last_as_long_as_the_hand() {
    assert!(Note::outlives("ThTd", &[Action::Check, Action::Raise(7), Action::Raise(28)]));
    assert!(!Note::outlives("ThTd", &[Action::Check]));
    assert!(!Note::outlives("ThTd", &[Action::Check, Action::Raise(14), Action::Raise(56)]));
    assert!(!Note::outlives("AhAd", &[Action::Check, Action::Raise(7), Action::Raise(28)]));
}

/// A blueprint that knows nothing plays every size alike, so the likeliest bet is the one with the
/// most names: into a limped pot, the least.
#[test]
fn a_dirac_bot_takes_the_likeliest_bet_and_not_the_likeliest_size() {
    let recall = Witness::try_arrange(
        Turn::Choice(1),
        Arrangement::from(Card::parse("ThTd8c5dTc").expect("cards")),
        vec![Action::Call(1), Action::Check],
    )
    .expect("a legal line");
    let head = recall.head();
    let peak = Agent::new(Bot::new(false, true), Runout::blueprint())
        .policy(&recall)
        .into_iter()
        .find(|(_, mass)| *mass == 1.0)
        .map(|(edge, _)| head.snap(head.actionize(edge)));
    assert_eq!(peak, Some(head.raise()));
}
