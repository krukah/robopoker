use super::super::path::*;
use crate::*;
use pokerkit::*;

#[test]
fn bijective_path_empty() {
    let edges = vec![];
    let paths = Vec::<Edge>::from(Path::<1>::from(edges.clone()));
    assert_eq!(edges, paths);
}

#[test]
fn bijective_str_empty() {
    let path = Path::<1>::default();
    let text = path.to_string();
    assert_eq!(text, "");
    assert_eq!(path, Path::try_from(text.as_str()).unwrap());
}

#[test]
fn bijective_str_nonempty() {
    let path = (0..).map(|_| Edge::random()).take(5).collect::<Path>();
    let text = path.to_string();
    assert_eq!(path, Path::try_from(text.as_str()).unwrap());
}

#[test]
fn bijective_path_edges() {
    let edges = (0..)
        .map(|_| Edge::random())
        .take(Path::<1>::CAPACITY)
        .collect::<Vec<Edge>>();
    let paths = Vec::<Edge>::from(Path::<1>::from(edges.clone()));
    assert_eq!(edges, paths);
}

#[test]
fn bijective_path_collect() {
    let edges = (0..).map(|_| Edge::random()).take(5).collect::<Vec<Edge>>();
    let collected = Path::<1>::from(edges.clone()).into_iter().collect::<Vec<Edge>>();
    assert_eq!(edges, collected);
}

#[test]
fn length() {
    let n = rand::random::<u64>() % (Path::<1>::CAPACITY + 1) as u64;
    let n = n as usize;
    let path = (0..).map(|_| Edge::random()).take(n).collect::<Path>();
    assert_eq!(path.length(), n);
}

#[test]
fn double_ended_iterator() {
    let path = (0..).map(|_| Edge::random()).take(5).collect::<Path>();
    let forward = path;
    let reverse = path
        .into_iter()
        .rev()
        .collect::<Vec<Edge>>()
        .into_iter()
        .rev()
        .collect::<Path>();
    assert_eq!(forward, reverse);
}

#[test]
fn subgame_aggression() {
    let path = [
        // this one is a late street some aggressions
        Edge::Draw,
        Edge::Raise(Odds::new(1, 2)),
        Edge::Call,
        Edge::Call,
        // new street
        Edge::Draw,
        Edge::Check,
        Edge::Check,
        Edge::Check,
        // new street
        Edge::Draw,
        Edge::Raise(Odds::new(1, 1)),
        Edge::Shove,
        Edge::Fold,
    ]
    .into_iter()
    .collect::<Path>();
    assert_eq!(path.aggression(), 2);
    let path = [
        // this one has no aggressions, new street
        Edge::Draw,
        Edge::Check,
        Edge::Check,
        Edge::Check,
    ]
    .into_iter()
    .collect::<Path>();
    assert_eq!(path.aggression(), 0);
}

/// Wide paths round-trip across word boundaries: forward iteration, reverse iteration,
/// length, and Display/parse all agree beyond the single-word 12-edge capacity.
#[test]
fn wide_path_crosses_word_boundaries() {
    let edges = (0..).map(|_| Edge::random()).take(30).collect::<Vec<Edge>>();
    let path = edges.iter().copied().collect::<Path<4>>();
    assert_eq!(path.length(), 30);
    assert_eq!(path.into_iter().collect::<Vec<_>>(), edges);
    assert_eq!(path.into_iter().rev().collect::<Vec<_>>(), edges.iter().rev().copied().collect::<Vec<_>>());
    assert_eq!(path, Path::<4>::try_from(path.to_string().as_str()).unwrap());
    assert_eq!(path, Path::<4>::from(path.words()));
    assert_eq!(
        path.aggression(),
        edges
            .iter()
            .rev()
            .take_while(|e| e.is_choice())
            .filter(|e| e.is_aggro())
            .count()
    );
}

/// A word-0-only wide path narrows losslessly to u64; any populated upper
/// word makes the narrowing panic instead of silently truncating.
#[test]
fn wide_path_narrowing_is_loud() {
    let narrow = (0..).map(|_| Edge::random()).take(5).collect::<Path<4>>();
    assert_eq!(u64::from(narrow), narrow.words()[0]);
    let wide = (0..).map(|_| Edge::random()).take(20).collect::<Path<4>>();
    assert!(std::panic::catch_unwind(|| u64::from(wide)).is_err(), "lossy narrowing must panic");
}

/// Overflow is a panic, not a silent truncation.
#[test]
fn overflow_panics() {
    let extra = (0..)
        .map(|_| Edge::random())
        .take(Path::<1>::CAPACITY + 1)
        .collect::<Vec<_>>();
    assert!(
        std::panic::catch_unwind(|| extra.into_iter().collect::<Path<1>>()).is_err(),
        "collecting past capacity must panic"
    );
}

/// Marathon raise wars overflow one street's capacity; the saturating
/// constructor windows instead of panicking.
#[test]
fn saturated_truncates_at_capacity() {
    let war = std::iter::repeat_n(Edge::Raise(Odds::new(1, 1)), Path::<1>::CAPACITY + 9);
    let path = Path::<1>::saturated(war);
    assert_eq!(Vec::<Edge>::from(path).len(), Path::<1>::CAPACITY);
}

/// The window keeps the LAST edges: the head is pushed out so the
/// trailing aggression the key derives from stays truthful.
#[test]
fn saturated_keeps_tail() {
    let head = [Edge::Check, Edge::Call];
    let tail = std::iter::repeat_n(Edge::Raise(Odds::new(1, 1)), Path::<1>::CAPACITY);
    let path = Path::<1>::saturated(head.iter().copied().chain(tail.clone()));
    assert_eq!(Vec::<Edge>::from(path), tail.collect::<Vec<_>>());
}

/// Windowing preserves `aggression` — the property that motivates
/// keeping the tail, since `choices` is derived from it.
#[test]
fn saturated_preserves_aggression() {
    let war = std::iter::repeat_n(Edge::Raise(Odds::new(1, 1)), Path::<1>::CAPACITY + 6);
    let path = Path::<1>::saturated(std::iter::once(Edge::Check).chain(war));
    assert_eq!(path.aggression(), Path::<1>::CAPACITY, "every windowed edge is aggressive");
}
