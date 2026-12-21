//! Abstraction version controlling clustering parameters and table names.

/// Abstraction version controlling clustering parameters and table names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "cli", derive(clap::ValueEnum))]
pub enum Version {
    /// K=256 clustering with debiased Sinkhorn metric. Tables suffixed `_v1`. The only live
    /// version; carries the pluribus-faithful grid with no SPR axis on the `InfoSet` key.
    #[default]
    V1,
}

static VERSION: std::sync::OnceLock<Version> = std::sync::OnceLock::<Version>::new();

impl Version {
    /// Database table suffix for this version.
    #[must_use]
    pub fn suffix(self) -> &'static str {
        match self {
            Self::V1 => "_v1",
        }
    }

    /// Suffix of the clustering tables this version reads from. These are expensive to
    /// recompute and depend only on K-means / Sinkhorn parameters, not on the bet-sizing grid,
    /// so they outlive regime churn.
    #[must_use]
    pub fn clustering_suffix(self) -> &'static str {
        match self {
            Self::V1 => "_v1",
        }
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::V1 => write!(f, "v1"),
        }
    }
}

impl Version {
    /// Returns the active version. Defaults to V1.
    pub fn current() -> Version {
        *VERSION.get_or_init(|| Version::V1)
    }

    /// Sets the active version. Must be called before any table access. Panics if called twice with
    /// different values.
    pub fn init_version(v: Version) {
        if let Err(existing) = VERSION.set(v) {
            assert_eq!(existing, v, "version already set to {existing:?}, cannot change to {v:?}");
        }
    }
}
