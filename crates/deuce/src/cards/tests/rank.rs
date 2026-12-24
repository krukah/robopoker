use super::super::rank::*;

#[test]
fn bijective_u8() {
    let rank = Rank::Five;
    assert_eq!(rank, Rank::from(u8::from(rank)));
}

#[test]
fn bijective_u16() {
    let rank = Rank::Five;
    assert_eq!(rank, Rank::from(u16::from(rank)));
}

#[test]
fn injective_u64() {
    assert_eq!(u64::from(Rank::Five), 0b1111000000000000);
}
