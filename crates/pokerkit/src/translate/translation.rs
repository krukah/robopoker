//! Runtime-dispatched action-translation policy.
//!
//! Global `OnceLock` like [`crate::Regime`], set at startup via [`Translation::init_translation`]
//! (`--translation <name>` on the CLI). `Regime` selects which abstract tree to train against;
//! `Translation` selects how to map an external opponent's off-tree raise onto that tree at
//! inference time. Both are static config — neither changes per-decision.

use crate::translate::*;
use rand::Rng;

/// Action-translation policy. Each variant names a canonical algorithm; resolve runs that
/// algorithm against a [`Lattice`] and a [`Scalar`] to produce a [`Translated<P, F>`].
///
/// The snap-family variants (`Snap`, `Harmonic`, `Phargmax`) always return [`Translated::Snap`]
/// — they map an off-grid raise onto the abstract grid one way or another.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "cli", derive(clap::ValueEnum))]
pub enum Translation {
    /// Deterministic L1 nearest. Reproduces the pre-existing `Game::edgify` snap.
    #[default]
    Snap,
    /// Randomized pseudo-harmonic mapping (Ganzfried-Sandholm 2013).
    Harmonic,
    /// Deterministic argmax variant of [`Self::Harmonic`] for replay.
    Phargmax,
    /// Brown-style abstraction-free (Modicum 2018). Snaps only when the
    /// raise lands exactly on a grid anchor; otherwise emits
    /// [`Translated::Free`] carrying the caller's off-grid value.
    Exact,
}

impl Translation {
    /// Resolve `observed` against `lattice` end-to-end. The `free` value
    /// is the off-grid representation the caller will receive back via
    /// [`Translated::Free`] when a Brown-style variant elects not to
    /// snap. Today's variants never read it; it is moved unconditionally
    /// to keep the call site shape stable across future variants.
    pub fn resolve<A, P, F, R>(
        &self,
        observed: Scalar<A>,
        lattice: &Lattice<A, P>,
        free: F,
        rng: &mut R,
    ) -> Translated<P, F>
    where
        A: Axis,
        P: Copy,
        R: Rng + ?Sized,
    {
        match self {
            Self::Snap => Translated::Snap(*lattice.payload(lattice.snap(observed))),
            Self::Phargmax => Translated::Snap(*lattice.payload(lattice.phargmax(observed))),
            Self::Harmonic => Translated::Snap(*lattice.payload(lattice.harmonic(observed, rng))),
            Self::Exact => match lattice.exact(observed) {
                Some(anchor) => Translated::Snap(*lattice.payload(anchor)),
                None => Translated::Free(free),
            },
        }
    }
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
    /// Returns the active translation. Defaults to `Snap` if [`Translation::init_translation`]
    /// was never called. Binaries should require explicit `--translation` via clap.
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
