use super::super::field::*;
use super::super::*;
use pokerkit::*;

#[test]
fn live_roundtrips_u16() {
    let live = [0, 2, 5].into_iter().collect::<Live>();
    assert_eq!(live, Live::from(u16::from(live)));
    assert_eq!(live.count(), 3);
    assert!(live.contains(0));
    assert!(!live.contains(1));
    assert!(live.contains(5));
}

#[test]
fn live_seats_ascending() {
    let live = [5, 0, 2].into_iter().collect::<Live>();
    assert_eq!(live.seats().collect::<Vec<_>>(), vec![0, 2, 5]);
}

#[test]
fn field_roundtrips_i32() {
    // Heads-up build: Field is a ZST and always packs to 0.
    if N == 2 {
        assert_eq!(i32::from(Field::default()), 0);
        assert_eq!(std::mem::size_of::<Field>(), 0);
        return;
    }
    let field = Field::new([0, 3, 4].into_iter().collect::<Live>(), 3);
    assert_eq!(field, Field::from(i32::from(field)));
    assert_eq!(field.hero(), 3);
    assert_eq!(field.count(), 3);
}

#[test]
fn field_multiway_absorbs_folds() {
    // Field payload only exists in a multiway build; heads-up it is a ZST.
    if N == 2 {
        return;
    }
    let game = FunTable::root();
    let dealer = game.dealer().position();
    let offset = (game.turn().position() + 6 - dealer) % 6;
    let field = game.apply(Action::Fold).field();
    assert_eq!(field.count(), 5);
    assert!(!field.live().contains(offset), "folded seat absorbed");
}
