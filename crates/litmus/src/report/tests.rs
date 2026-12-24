use super::render::*;

/// Regression: `O` is `Edge::Check`. Printing it bare reads as "open",
/// which inverts how every `flop_cbet` / `flop_air` assertion scans.
#[test]
fn check_glyph_does_not_read_as_open() {
    assert_eq!(Render::edge_label("O"), "check");
    assert_eq!(Render::edge_label("!"), "jam");
    assert_eq!(Render::edge_label("F"), "fold");
}

/// Sizes are self-describing and must survive verbatim.
#[test]
fn sizes_pass_through() {
    assert_eq!(Render::edge_label("2bb"), "2bb");
    assert_eq!(Render::edge_label("1:2"), "1:2");
}

/// The labels must agree with the parser they claim to describe.
#[test]
fn labels_agree_with_parse_edge() {
    use kicker::Edge;
    assert_eq!(crate::Catalog::parse_edge("O").unwrap(), Edge::Check);
    assert_eq!(crate::Catalog::parse_edge("!").unwrap(), Edge::Shove);
    assert_eq!(crate::Catalog::parse_edge("F").unwrap(), Edge::Fold);
}
