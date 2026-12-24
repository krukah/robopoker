use super::super::shape::*;

impl Shape {
    fn literal(terms: &[(&'static str, &str)]) -> Self {
        Self::of(terms.iter().map(|(k, v)| (*k, v.to_string())))
    }
}

/// The rendering is a wire format: a row written before [`Shape`] existed has to read back
/// equal to the shape that produced it, or the trainer refuses to resume against a
#[test]
fn rendering_round_trips() {
    let live = Shape::common();
    assert_eq!(live.to_string().parse::<Shape>().expect("parses"), live);
}

/// Term order is part of the contract — the stored text is compared verbatim, so two shapes
/// with the same terms in a different order are not interchangeable.
#[test]
fn order_is_part_of_the_format() {
    assert_eq!(Shape::literal(&[("A", "1"), ("B", "2")]).to_string(), "A=1;B=2");
    assert_ne!(Shape::literal(&[("A", "1"), ("B", "2")]), Shape::literal(&[("B", "2"), ("A", "1")]));
}

/// A changed term reports both sides; untouched terms stay out of it.
#[test]
fn diff_names_only_what_moved() {
    let diff = Shape::literal(&[("A", "1"), ("B", "2")]).diff(&Shape::literal(&[("A", "1"), ("B", "3")]));
    assert_eq!(diff, "  - B=2\n  + B=3");
}

/// A term added on one side is one changed key, not a deletion plus an
/// insertion — the failure mode of diffing rendered text by splitting it.
#[test]
fn diff_handles_a_new_term() {
    assert_eq!(Shape::literal(&[("A", "1")]).diff(&Shape::literal(&[("A", "1"), ("N", "2")])), "  + N=2");
}

/// Equal shapes diff to nothing, which is what `audit` reads as no drift.
#[test]
fn identical_shapes_do_not_differ() {
    assert!(Shape::common().diff(&Shape::common()).is_empty());
}

/// A term without `=` is a corrupt row, not a silently empty shape.
#[test]
fn malformed_terms_are_rejected() {
    assert!("A=1;garbage".parse::<Shape>().is_err());
}
