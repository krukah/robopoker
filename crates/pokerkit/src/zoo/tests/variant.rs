use super::super::variant::*;

/// Every bot either plays or is retired, and only the ones that play have a way in.
#[test]
fn retired_bots_keep_a_name_and_nothing_else() {
    let (retired, playing): (Vec<Variant>, Vec<Variant>) = Variant::all().iter().partition(|bot| bot.retired());
    assert_eq!(retired.len(), 4);
    assert!(
        retired
            .iter()
            .all(|bot| !bot.live_spawnable() && Variant::parse(bot.label()).is_none())
    );
    assert!(playing.iter().all(|bot| Variant::parse(bot.label()) == Some(*bot)));
}
