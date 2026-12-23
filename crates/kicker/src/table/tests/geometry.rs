use super::super::geometry::*;

#[test]
fn boundaries_partition_spr_axis() {
    assert_eq!(SPR::from_spr(0.0), SPR::Committed);
    assert_eq!(SPR::from_spr(1.5), SPR::Committed);
    assert_eq!(SPR::from_spr(1.51), SPR::Low);
    assert_eq!(SPR::from_spr(4.0), SPR::Low);
    assert_eq!(SPR::from_spr(4.01), SPR::Mid);
    assert_eq!(SPR::from_spr(10.0), SPR::Mid);
    assert_eq!(SPR::from_spr(10.01), SPR::Deep);
    assert_eq!(SPR::from_spr(100.0), SPR::Deep);
}

#[test]
fn tag_roundtrips() {
    for g in [SPR::Committed, SPR::Low, SPR::Mid, SPR::Deep] {
        assert_eq!(SPR::from(g.tag()), g);
    }
}
