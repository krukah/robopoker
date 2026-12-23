#![cfg(feature = "shortdeck")]

use super::super::hand_iter::*;
use crate::*;

#[test]
fn choose_2_shortdeck() {
    let mut iter = HandIterator::from((2, Hand::from(0)));
    assert_eq!(iter.next(), Some(Hand::from(0b110000000000000000)));
}
