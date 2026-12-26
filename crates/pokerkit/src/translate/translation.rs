//! Runtime-dispatched action-translation policy.
//!
//! Global `OnceLock` like [`crate::Regime`], set at startup via [`Translation::init_translation`]
//! (`--translation <name>` on the CLI). `Regime` selects which abstract tree to train against;
//! `Translation` selects how to map an external opponent's off-tree raise onto that tree at
//! inference time. Both are static config — neither changes per-decision.

/// The `--translation` name of a [`crate::Translate`] policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "cli", derive(clap::ValueEnum))]
pub enum Translation {
    Snap,
    /// What Pluribus plays outside search.
    #[default]
    Harmonic,
    Phargmax,
    /// Nests off-tree raises in search, and reads them as [`crate::Hybrid`] elsewhere.
    Exact,
}

impl std::fmt::Display for Translation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Snap => write!(f, "snap"),
            Self::Harmonic => write!(f, "harmonic"),
            Self::Phargmax => write!(f, "phargmax"),
            Self::Exact => write!(f, "exact"),
        }
    }
}

static TRANSLATION: std::sync::OnceLock<Translation> = std::sync::OnceLock::<Translation>::new();

impl Translation {
    /// Returns the active translation. Falls back to `Snap`, not the CLI default, if
    /// [`Translation::init_translation`] was never called, so library code and tests that never
    /// parse a config stay deterministic.
    pub fn current() -> Translation {
        *TRANSLATION.get_or_init(|| Translation::Snap)
    }

    /// Sets the active translation. Must be called before any inference path
    /// queries it. Panics if called twice with different values.
    pub fn init_translation(l: Translation) {
        if let Err(existing) = TRANSLATION.set(l) {
            assert_eq!(existing, l, "translation already set to {existing:?}, cannot change to {l:?}");
        }
    }
}
