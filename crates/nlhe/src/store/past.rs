use super::*;
use kicker::*;
use pokerkit::*;

/// The blueprint's `past` column: a key's [`Hindsight`] words as `BYTEA`, each little-endian,
/// the street's first. Only [`Self::hindsight`] needs to know the key type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Past {
    words: [u64; WORDS + HINDSIGHT_WORDS],
    len: usize,
}

impl Past {
    /// A live hand's key under the active lookback.
    pub fn recalled<R>(recall: &R) -> Self
    where
        R: Recall,
    {
        Recollection::from(recall).active()
    }

    /// The hindsight, read as `H`. Panics if the row was written under another lookback.
    pub fn hindsight<H>(&self) -> H
    where
        H: Hindsight,
    {
        assert_eq!(self.len(), H::WORDS, "past column holds another lookback's hindsight");
        H::unpack(self.words().into_iter())
    }

    /// The current street, under any lookback: every [`Hindsight`]'s words begin with it.
    pub fn subgame(&self) -> Subgame {
        Myopic::unpack(self.words().into_iter()).subgame()
    }

    /// The column's bytes: each live word little-endian, the street's first.
    pub fn bytes(&self) -> Vec<u8> {
        self.words()
            .into_iter()
            .take(self.len())
            .flat_map(u64::to_le_bytes)
            .collect()
    }

    fn words(&self) -> [u64; WORDS + HINDSIGHT_WORDS] {
        self.words
    }

    fn len(&self) -> usize {
        self.len
    }

    fn widen(bytes: &[u8]) -> Result<Self, Box<dyn std::error::Error + Sync + Send>> {
        let len = bytes.len() / 8;
        if bytes.len().is_multiple_of(8) && len <= WORDS + HINDSIGHT_WORDS {
            Ok(Self {
                words: std::array::from_fn(|i| {
                    if i < len {
                        u64::from_le_bytes(bytes[8 * i..8 * (i + 1)].try_into().expect("chunk"))
                    } else {
                        0
                    }
                }),
                len,
            })
        } else {
            Err(format!("past BYTEA of {} bytes is not a key", bytes.len()).into())
        }
    }
}

impl<H> From<H> for Past
where
    H: Hindsight,
{
    fn from(hindsight: H) -> Self {
        let mut words = hindsight.words();
        Self {
            words: std::array::from_fn(|_| words.next().unwrap_or(0)),
            len: H::WORDS,
        }
    }
}

impl<H> From<&NlheInfo<H>> for Past
where
    H: Hindsight,
{
    fn from(info: &NlheInfo<H>) -> Self {
        Self::from(info.hindsight())
    }
}

impl tokio_postgres::types::ToSql for Past {
    fn to_sql(
        &self,
        _: &tokio_postgres::types::Type,
        out: &mut tokio_postgres::types::private::BytesMut,
    ) -> Result<tokio_postgres::types::IsNull, Box<dyn std::error::Error + Sync + Send>> {
        out.extend_from_slice(&self.bytes());
        Ok(tokio_postgres::types::IsNull::No)
    }

    fn accepts(ty: &tokio_postgres::types::Type) -> bool {
        *ty == tokio_postgres::types::Type::BYTEA
    }

    tokio_postgres::types::to_sql_checked!();
}

impl<'row> tokio_postgres::types::FromSql<'row> for Past {
    fn from_sql(
        ty: &tokio_postgres::types::Type,
        raw: &'row [u8],
    ) -> Result<Self, Box<dyn std::error::Error + Sync + Send>> {
        <&[u8] as tokio_postgres::types::FromSql>::from_sql(ty, raw).and_then(Self::widen)
    }

    fn accepts(ty: &tokio_postgres::types::Type) -> bool {
        *ty == tokio_postgres::types::Type::BYTEA
    }
}
