use crate::*;

#[test]
fn exact_size() {
    let hand = Hand::try_from("2c 5d Th Qs As").unwrap();
    let mut seq = Lehmer::from(42).arrange(hand);
    assert_eq!(seq.len(), 5);
    seq.next();
    assert_eq!(seq.len(), 4);
    seq.next_back();
    assert_eq!(seq.len(), 3);
}

#[test]
fn double_ended() {
    let hand = Hand::try_from("2c 5d Th Qs As").unwrap();
    let perm = Lehmer::from(77);
    let forward = perm.arrange(hand).collect::<Vec<_>>();
    let backward = perm.arrange(hand).rev().collect::<Vec<_>>();
    assert_eq!(forward.into_iter().rev().collect::<Vec<_>>(), backward);
}

#[test]
fn fused() {
    let hand = Hand::try_from("7h Kd").unwrap();
    let mut seq = Lehmer::from(1).arrange(hand);
    seq.next();
    seq.next();
    assert_eq!(seq.next(), None);
    assert_eq!(seq.next(), None);
    assert_eq!(seq.next(), None);
}

#[test]
fn collect_into_hand() {
    let hand = Hand::try_from("2c 5d Th Qs As").unwrap();
    let seq = Lehmer::from(42).arrange(hand);
    assert_eq!(seq.collect::<Hand>(), hand);
}

#[test]
fn empty_seq() {
    let seq = Lehmer::identity().arrange(Hand::empty());
    assert_eq!(seq.len(), 0);
    assert_eq!(seq.collect::<Vec<_>>(), vec![]);
}
