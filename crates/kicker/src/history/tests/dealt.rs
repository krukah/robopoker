use crate::*;
use deuce::*;
use rand::SeedableRng;
use rand::rngs::SmallRng;
use rand::seq::IndexedRandom;

/// A seat sees its own cards and the board so far, and never what is still to come.
#[test]
fn a_seat_sees_no_more_than_it_should() {
    let ref mut rng = SmallRng::seed_from_u64(0);
    (0..1 << 8).for_each(|_| {
        let cards = Dealt::random(rng);
        let mut line = Vec::new();
        while let Turn::Choice(actor) = cards.game(&line).expect("a legal line").turn() {
            let game = cards.game(&line).expect("a legal line");
            let seen = cards.witness(actor, &line).expect("a legal line");
            assert!(seen.can_play());
            assert_eq!(seen.head().stacks(), game.stacks());
            assert_eq!(Hand::from(game.board()), *seen.seen().public());
            assert_eq!(Hand::from(game.seats()[actor].cards()), *seen.seen().pocket());
            line.push(*game.legal().choose(rng).expect("an action"));
        }
        let paid = cards.game(&line).expect("a legal line").settlements();
        assert_eq!(paid.iter().map(Settlement::won).sum::<pokerkit::Chips>(), 0);
    });
}
