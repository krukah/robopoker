use super::super::*;
use super::live::*;
use kicker::*;
use mccfr::*;
use nesting::*;
use rand::SeedableRng;
use rand::rngs::SmallRng;
use subgame::*;

/// The villain reads any big bet as the grid's biggest, and calls it as often. A set bets more.
#[test]
fn a_set_leaves_the_grid_to_win_more() {
    let recall = Spot::facing(Spot::NUTS, &[]);
    let action = NlheEncoder::covering().respond(&Book::default(), &recall, Seed::from(0));
    assert!(recall.head().is_allowed(&action));
    assert!(recall.head().strays(action, 0), "a set plays {action}");
}

/// A set that checks wins more by raising later than by going on as the blueprint would.
#[test]
fn a_hero_goes_on_in_the_way_that_wins_most() {
    let ref blueprint = Book::default();
    let ref recall = Spot::facing(Spot::NUTS, &[]);
    let ref mut rng = SmallRng::seed_from_u64(0);
    let check = NestEdge::Game(NlheEdge::from(Edge::Check));
    let one = NlheEncoder::covering()
        .response::<_, 1>(blueprint, recall)
        .value(check, rng);
    let all = NlheEncoder::covering()
        .response::<_, { Bias::COUNT }>(blueprint, recall)
        .value(check, rng);
    assert!(all > one, "it wins {all:.1}, and {one:.1} on the blueprint");
}
