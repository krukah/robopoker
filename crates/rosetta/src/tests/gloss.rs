use crate::*;
use deuce::*;
use kicker::*;

/// The wire contract the analysis frontend reads off `/topology/gloss`.
#[test]
fn wire_shape_is_abs_name_description() {
    assert_eq!(
        serde_json::to_string(&Gloss::from((
            Abstraction::from((Street::Flop, 9)),
            String::from("top pair, weak kicker"),
            String::from("Flop bucket 9 of 256."),
        )))
        .expect("serialize"),
        r#"{"abs":"F::09","name":"top pair, weak kicker","description":"Flop bucket 9 of 256."}"#
    );
}

#[test]
fn wire_round_trips() {
    let gloss = Gloss::from((
        Abstraction::from((Street::Turn, 195)),
        String::from("no pair, high board"),
        String::from("Turn bucket 195 of 256."),
    ));
    let back = serde_json::from_str::<Gloss>(&serde_json::to_string(&gloss).expect("serialize")).expect("deserialize");
    assert_eq!(gloss.abs(), back.abs());
    assert_eq!(gloss.name(), back.name());
    assert_eq!(gloss.description(), back.description());
}

impl Gloss {
    fn profile(index: usize, hands: &[&str]) -> Profile {
        Profile::from((
            Census::from((Abstraction::from((Street::Flop, index)), hands.len(), 0.5, 0.62, 0.11)),
            hands
                .iter()
                .map(|obs| Observation::try_from(*obs).expect("parses"))
                .collect::<Vec<Observation>>(),
        ))
    }

    /// Both buckets sit on high boards, so the texture carries no lift and no
    /// texture term is earned — which leaves the class and its kicker.
    fn street() -> Vec<Profile> {
        vec![
            Self::profile(0, &["As2h ~ Ad7c9s", "Ks2h ~ Kd7c9s", "Qs3h ~ Qd7c9s", "As4h ~ Ad7c8s"]),
            Self::profile(1, &["5s4h ~ Ad7c9s", "6s3h ~ Kd7c9s", "5s2h ~ Qd7c9s", "6s4h ~ Ad7c8s"]),
        ]
    }

    fn named(index: usize) -> String {
        let street = Self::street();
        String::from(Self::from((&street[index], &Baseline::from(street.as_slice()))).name())
    }
}

#[test]
fn a_decisive_class_leads_the_name_and_takes_its_kicker() {
    assert_eq!("top pair, weak kicker · 62%±11", Gloss::named(0));
}

#[test]
fn the_description_names_what_is_distinctive() {
    let street = Gloss::street();
    let gloss = Gloss::from((&street[0], &Baseline::from(street.as_slice())));
    assert!(gloss.description().contains("Distinctive: top pair +50 pts"), "{}", gloss.description());
}

#[test]
fn a_bucket_that_missed_says_so() {
    assert_eq!("no pair · 62%±11", Gloss::named(1));
}
