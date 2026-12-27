use rand::SeedableRng;
use rand::rngs::SmallRng;
use std::hash::Hash;
use std::hash::Hasher;

/// Where a solve gets its randomness: a generator per stream, so that a solve repeats itself
/// whatever order its trees happen to grow in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Seed(u64);

impl From<u64> for Seed {
    fn from(seed: u64) -> Self {
        Self(seed)
    }
}

impl Seed {
    /// The one seed that belongs to `key`.
    pub fn of<K>(key: K) -> Self
    where
        K: Hash,
    {
        let ref mut hasher = std::hash::DefaultHasher::new();
        key.hash(hasher);
        Self(hasher.finish())
    }

    pub fn rng<K>(self, stream: K) -> SmallRng
    where
        K: Hash,
    {
        SmallRng::seed_from_u64(Self::of((self, stream)).0)
    }
}
