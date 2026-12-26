use crate::*;
use pokerkit::*;

/// A compact sequence of abstract edges packed into `W` 64-bit words.
///
/// `W` counts **words, not bits**: the word is pinned to `u64` by the backing `[u64; W]`, and
/// each word packs up to [`pokerkit::MAX_PATH_EDGES`] (`⌊64/5⌋ = 12`) edges at 5 bits apiece in
/// its low 60 bits — the historical single-u64 layout — so total capacity is `W * 12` edges
/// with no edge straddling a word boundary (the top 4 bits of each word sit idle).
#[derive(Debug, Clone, Copy, Eq, Hash, PartialEq, Ord, PartialOrd)]
pub struct Path<const W: usize = 1>([u64; W]);

impl<const W: usize> Default for Path<W> {
    fn default() -> Self {
        Self([0; W])
    }
}

impl<const W: usize> Path<W> {
    const SEPARATOR: &'static str = "/";
    /// Maximum number of edges this width can hold.
    pub const CAPACITY: usize = W * pokerkit::MAX_PATH_EDGES;

    /// A sliding window over the last [`Self::CAPACITY`] edges — older edges are pushed out as
    /// newer ones arrive.
    ///
    /// The `FromIterator` collect PANICS past capacity, deliberately: in training, silent
    /// truncation would collide two different histories onto one info-set key and cross-
    /// contaminate their regrets — the failure mode that motivated widening `Path` for 6-max.
    pub fn saturated<I>(edges: I) -> Self
    where
        I: IntoIterator<Item = Edge>,
    {
        let edges = edges.into_iter().collect::<Vec<_>>();
        let skip = edges.len().saturating_sub(Self::CAPACITY);
        edges.into_iter().skip(skip).collect()
    }

    /// Number of edges in this path.
    pub fn length(&self) -> usize {
        self.0.iter().map(|w| (68 - w.leading_zeros() as usize) / 5).sum()
    }

    /// Aggression: count of trailing aggressive edges (for bet sizing grid selection).
    /// kinda wanna deprecate, dangerous if truncated
    pub fn aggression(&self) -> usize {
        self.into_iter()
            .rev()
            .take_while(Edge::is_choice)
            .filter(Edge::is_aggro)
            .count()
    }

    /// Street derived from counting Draw edges.
    /// 0 draws = Pref, 1 = Flop, 2 = Turn, 3+ = River.
    pub fn street(&self) -> deuce::Street {
        match self.into_iter().filter(Edge::is_chance).count() {
            0 => deuce::Street::Pref,
            1 => deuce::Street::Flop,
            2 => deuce::Street::Turn,
            _ => deuce::Street::Rive,
        }
    }

    /// The raw packed words, least-significant word first.
    pub const fn words(&self) -> [u64; W] {
        self.0
    }

    /// Street-scoped accumulation: extends the path with an edge, resetting
    /// on chance. Only the current street feeds [`Self::aggression`], and a
    /// full-hand accumulation could overflow street-sized capacity multiway.
    #[must_use]
    pub fn flow(self, edge: Edge) -> Self {
        if edge.is_chance() {
            Self::default()
        } else {
            self.into_iter().chain(std::iter::once(edge)).collect()
        }
    }

    /// Stows the `i`-th edge's 5-bit payload into its word slot.
    const fn stow(mut words: [u64; W], (i, byte): (usize, u64)) -> [u64; W] {
        words[i / MAX_PATH_EDGES] |= byte << (5 * (i % MAX_PATH_EDGES));
        words
    }

    /// The lowest slot's 5-bit payload (0 when empty).
    const fn head(&self) -> u8 {
        (self.0[0] & 0x1F) as u8
    }

    /// Shifts every word right one slot, carrying each neighbor's lowest
    /// edge into the vacated top slot (bit `5 * (MAX_PATH_EDGES - 1)`).
    fn shift(&mut self) {
        for i in 0..W {
            self.0[i] >>= 5;
            if i + 1 < W {
                self.0[i] |= (self.0[i + 1] & 0x1F) << (5 * (MAX_PATH_EDGES - 1));
            }
        }
    }
}

impl<const W: usize> serde::Serialize for Path<W> {
    fn serialize<S>(&self, s: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        s.serialize_str(&self.to_string())
    }
}

impl<'de, const W: usize> serde::Deserialize<'de> for Path<W> {
    fn deserialize<D>(d: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s: String = serde::Deserialize::deserialize(d)?;
        Self::try_from(s.as_str()).map_err(serde::de::Error::custom)
    }
}

impl<const W: usize> Arbitrary for Path<W> {
    fn random() -> Self {
        let n = rand::random_range(1..=Self::CAPACITY);
        (0..n).map(|_| Edge::random()).collect()
    }
}

/// `Vec<Edge>` isomorphism
/// we (un)pack the byte representation of the edges in a Path sequence
impl<const W: usize> From<Path<W>> for Vec<Edge> {
    fn from(path: Path<W>) -> Self {
        path.into_iter().collect()
    }
}

impl<const W: usize> From<Vec<Edge>> for Path<W> {
    fn from(edges: Vec<Edge>) -> Self {
        edges.into_iter().collect()
    }
}

/// Word-array isomorphism: trivial packing and unpacking.
impl<const W: usize> From<[u64; W]> for Path<W> {
    fn from(words: [u64; W]) -> Self {
        Self(words)
    }
}

/// u64 conversions fill / read word 0. Reading a wider path into 64 bits
/// asserts the upper words are empty — a lossy narrowing must be loud, never
/// silent. At `W = 1` the assert is over an empty slice and compiles away.
impl<const W: usize> From<u64> for Path<W> {
    fn from(value: u64) -> Self {
        let mut words = [0; W];
        words[0] = value;
        Self(words)
    }
}

impl<const W: usize> From<Path<W>> for u64 {
    fn from(path: Path<W>) -> Self {
        assert!(path.0[1..].iter().all(|&w| w == 0), "lossy narrowing of Path<{W}> to u64");
        path.0[0]
    }
}

impl<const W: usize> From<Path<W>> for i64 {
    fn from(path: Path<W>) -> Self {
        u64::from(path).cast_signed()
    }
}

impl<const W: usize> From<i64> for Path<W> {
    fn from(value: i64) -> Self {
        Self::from(value.cast_unsigned())
    }
}

impl<const W: usize> TryFrom<&str> for Path<W> {
    type Error = ParseError;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        if s.is_empty() {
            return Ok(Self::default());
        }
        s.split(Self::SEPARATOR)
            .map(Edge::try_from)
            .collect::<Result<Vec<_>, _>>()
            .map(Self::from)
    }
}

impl<const W: usize> std::fmt::Display for Path<W> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            (*self)
                .into_iter()
                .map(|e| e.to_string())
                .collect::<Vec<_>>()
                .join(Self::SEPARATOR)
        )
    }
}

#[allow(
    clippy::copy_iterator,
    reason = "Path is a packed edge word; a copy replays from the same position by design"
)]
impl<const W: usize> Iterator for Path<W> {
    type Item = Edge;

    fn next(&mut self) -> Option<Self::Item> {
        let head = self.head();
        (head != 0).then(|| self.shift()).map(|()| Edge::from(head))
    }
}

impl<const W: usize> DoubleEndedIterator for Path<W> {
    fn next_back(&mut self) -> Option<Self::Item> {
        let word = (0..W).rev().find(|&w| self.0[w] != 0)?;
        let shift = ((63u32.saturating_sub(self.0[word].leading_zeros())) / 5) * 5;
        let bloop = (self.0[word] >> shift) & 0x1F;
        if bloop == 0 {
            None
        } else {
            self.0[word] &= !(0x1F << shift);
            Some(Edge::from(bloop as u8))
        }
    }
}

impl<const W: usize> std::iter::FromIterator<Edge> for Path<W> {
    fn from_iter<T>(iter: T) -> Self
    where
        T: IntoIterator<Item = Edge>,
    {
        iter.into_iter()
            .map(u8::from)
            .map(u64::from)
            .enumerate()
            .inspect(|(i, _)| assert!(*i < Self::CAPACITY))
            .fold([0u64; W], Self::stow)
            .into()
    }
}

/// SQL codec, keyed on the width: a single-word `Path<1>` is the historical
/// `BIGINT` column (byte-identical to the live heads-up blueprint); wider
/// paths are `BYTEA` in little-endian word order. Encoding follows the
/// *column* type, and narrowing a populated wide path into `INT8` panics
/// loudly via the `u64` conversion.
#[cfg(feature = "sql")]
impl<const W: usize> Path<W> {
    /// The column's SQL type name for this width.
    pub const fn sql() -> &'static str {
        if W == 1 { "BIGINT" } else { "BYTEA" }
    }

    /// The column's postgres wire type for this width.
    pub fn kind() -> tokio_postgres::types::Type {
        if W == 1 {
            tokio_postgres::types::Type::INT8
        } else {
            tokio_postgres::types::Type::BYTEA
        }
    }

    /// Reassembles a path from `W` little-endian words.
    fn widen(bytes: &[u8]) -> Result<Self, Box<dyn std::error::Error + Sync + Send>> {
        (bytes.len() == 8 * W)
            .then(|| std::array::from_fn(|i| u64::from_le_bytes(bytes[8 * i..8 * (i + 1)].try_into().expect("chunk"))))
            .map(Self)
            .ok_or_else(|| format!("path BYTEA length {} != {W} words", bytes.len()).into())
    }
}

#[cfg(feature = "sql")]
impl<const W: usize> tokio_postgres::types::ToSql for Path<W> {
    fn to_sql(
        &self,
        ty: &tokio_postgres::types::Type,
        out: &mut tokio_postgres::types::private::BytesMut,
    ) -> Result<tokio_postgres::types::IsNull, Box<dyn std::error::Error + Sync + Send>> {
        if *ty == tokio_postgres::types::Type::INT8 {
            tokio_postgres::types::ToSql::to_sql(&i64::from(*self), ty, out)
        } else {
            tokio_postgres::types::ToSql::to_sql(
                &self.0.iter().copied().flat_map(u64::to_le_bytes).collect::<Vec<u8>>(),
                ty,
                out,
            )
        }
    }

    fn accepts(ty: &tokio_postgres::types::Type) -> bool {
        matches!(*ty, tokio_postgres::types::Type::INT8 | tokio_postgres::types::Type::BYTEA)
    }

    tokio_postgres::types::to_sql_checked!();
}

#[cfg(feature = "sql")]
impl<'row, const W: usize> tokio_postgres::types::FromSql<'row> for Path<W> {
    fn from_sql(
        ty: &tokio_postgres::types::Type,
        raw: &'row [u8],
    ) -> Result<Self, Box<dyn std::error::Error + Sync + Send>> {
        if *ty == tokio_postgres::types::Type::INT8 {
            <i64 as tokio_postgres::types::FromSql>::from_sql(ty, raw).map(Self::from)
        } else {
            <&[u8] as tokio_postgres::types::FromSql>::from_sql(ty, raw).and_then(Self::widen)
        }
    }

    fn accepts(ty: &tokio_postgres::types::Type) -> bool {
        matches!(*ty, tokio_postgres::types::Type::INT8 | tokio_postgres::types::Type::BYTEA)
    }
}
