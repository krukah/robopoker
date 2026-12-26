use super::super::engine::*;
use super::super::*;
use kicker::*;

#[test]
fn engine_default_is_seating() {
    let engine = Engine::<Seating>::default();
    assert_eq!(engine.core().live().game().pot(), Game::sblind() + Game::bblind());
}
