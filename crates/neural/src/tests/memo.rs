use super::super::memo::*;

#[test]
fn misses_compute_once() {
    let memo = Memo::<u8, u8>::default();
    let calls = std::cell::Cell::new(0);
    let miss = || {
        calls.set(calls.get() + 1);
        7
    };
    assert_eq!(memo.with(&1, miss, |&v| v), 7);
    assert_eq!(memo.with(&1, miss, |&v| v), 7);
    assert_eq!(calls.get(), 1);
}

#[test]
fn clear_forgets() {
    let mut memo = Memo::<u8, u8>::default();
    memo.with(&1, || 7, |_| ());
    memo.clear();
    assert!(memo.is_empty());
    assert_eq!(memo.with(&1, || 9, |&v| v), 9);
}
