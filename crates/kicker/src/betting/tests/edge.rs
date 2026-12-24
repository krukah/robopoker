use super::super::edge::*;
use super::super::*;
use deuce::Street;
use pokerkit::*;

#[test]
fn bijective_u8() {
    let edges = vec![Edge::Draw, Edge::Fold, Edge::Check, Edge::Call, Edge::Shove];
    let opens = OPENS.iter().map(|&n| Edge::Open(n));
    let raises = RAISES.iter().map(|&(n, d)| Edge::Raise(Odds::new(n, d)));
    for edge in edges.into_iter().chain(opens).chain(raises) {
        assert_eq!(edge, Edge::from(u8::from(edge)), "u8 roundtrip failed for {edge:?}");
    }
}

#[test]
fn bijective_u64() {
    let edges = vec![Edge::Draw, Edge::Fold, Edge::Check, Edge::Call, Edge::Shove];
    let opens = OPENS.iter().map(|&n| Edge::Open(n));
    let raises = RAISES.iter().map(|&(n, d)| Edge::Raise(Odds::new(n, d)));
    for edge in edges.into_iter().chain(opens).chain(raises) {
        assert_eq!(edge, Edge::from(u64::from(edge)), "u64 roundtrip failed for {edge:?}");
    }
}

#[test]
fn string_roundtrip() {
    let edges = vec![
        Edge::Draw,
        Edge::Fold,
        Edge::Check,
        Edge::Call,
        Edge::Shove,
        Edge::Open(2),
        Edge::Open(3),
        Edge::Open(8),
        Edge::Raise(Odds::new(1, 2)),
        Edge::Raise(Odds::new(1, 1)),
        Edge::Raise(Odds::new(3, 2)),
        Edge::Raise(Odds::new(2, 1)),
    ];
    for edge in edges {
        let s = edge.to_string();
        let parsed = Edge::try_from(s.as_str()).unwrap();
        assert_eq!(edge, parsed, "string roundtrip failed for {edge:?}");
    }
}

#[test]
fn backwards_compat_u64_bbs() {
    // Encoding: Edge::Open(5) = 4 | (1 << 19) | (5 << 3)
    let bbs_5 = 4u64 | (1 << 19) | (5 << 3);
    assert_eq!(Edge::from(bbs_5), Edge::Open(5));
    let bbs_2 = 4u64 | (1 << 19) | (2 << 3);
    assert_eq!(Edge::from(bbs_2), Edge::Open(2));
}

#[test]
fn raises_preflop_depth0_returns_opens() {
    let edges = Edge::raises(Street::Pref, 0).collect::<Vec<_>>();
    assert!(edges.iter().all(|e| matches!(e, Edge::Open(_))));
    assert_eq!(edges.len(), 4);
}

#[test]
fn raises_postflop_returns_raises() {
    for street in [Street::Flop, Street::Turn, Street::Rive] {
        for depth in 0..=2 {
            assert!(Edge::raises(street, depth).all(|e| matches!(e, Edge::Raise(_))));
        }
    }
}
