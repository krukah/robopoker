use super::past::*;
use kicker::*;
use pokerkit::*;
use tokio_postgres::types::*;

impl Past {
    fn round(self) -> Self {
        let ref mut bytes = private::BytesMut::new();
        self.to_sql(&Type::BYTEA, bytes).expect("encodes");
        Self::from_sql(&Type::BYTEA, bytes).expect("decodes")
    }

    fn river() -> impl Iterator<Item = Edge> {
        [Edge::Open(3), Edge::Call, Edge::Draw, Edge::Check, Edge::Call]
            .into_iter()
            .rev()
    }
}

#[test]
fn verbatim_round_trips() {
    let hindsight = Verbatim::recall(40, Past::river());
    assert_eq!(Past::from(hindsight).round().hindsight::<Verbatim>(), hindsight);
    assert_eq!(Past::from(hindsight).subgame(), hindsight.subgame());
}

/// The migration's `USING` clause rewrites a `BIGINT` past as exactly these bytes.
#[test]
fn myopic_bytea_is_the_bigint_little_endian() {
    let subgame = [Edge::Check, Edge::Shove].into_iter().collect::<Subgame>();
    let ref mut bytes = private::BytesMut::new();
    Past::from(Myopic::from(subgame))
        .to_sql(&Type::BYTEA, bytes)
        .expect("encodes");
    assert_eq!(bytes.len(), 8 * WORDS);
    assert_eq!(&bytes.as_ref()[..8], &i64::from(subgame).to_le_bytes());
    assert_eq!(Past::from(Myopic::from(subgame)).round().hindsight::<Myopic>(), Myopic::from(subgame));
}

#[test]
#[should_panic(expected = "another lookback")]
fn reading_another_lookback_panics() {
    let _ = Past::from(Gist::recall(8, Past::river())).hindsight::<Verbatim>();
}
