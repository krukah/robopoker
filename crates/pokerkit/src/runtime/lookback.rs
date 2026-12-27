//! How far back an info set remembers the betting, past the current street.

/// How far back an info set remembers the betting, past the current street.
///
/// The orthogonal axis to [`super::Regime`]: a regime fixes the bet menu, a lookback fixes what of
/// the path before the current street joins the key. Each variant names one `kicker::Hindsight`
/// type. `Street` remembers nothing and keeps the bare table names; every other lookback suffixes
/// its own tables.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "cli", derive(clap::ValueEnum))]
pub enum Lookback {
    /// The current street's edges only.
    Street,
    /// Pot at the start of the street, and who raised last on the street before.
    Initiative,
    /// Pot at the start of the street, and each earlier street's raise count and last raiser.
    #[default]
    Summary,
    /// Every earlier edge, exactly.
    Full,
}

static LOOKBACK: std::sync::OnceLock<Lookback> = std::sync::OnceLock::<Lookback>::new();

impl Lookback {
    /// Database table suffix for this lookback.
    pub fn suffix(self) -> &'static str {
        match self {
            Self::Street => "",
            Self::Initiative => "_initiative",
            Self::Summary => "_summary",
            Self::Full => "_full",
        }
    }

    /// Returns the active lookback. Falls back to `Street`, not the CLI default, if `init_lookback`
    /// was never called: `Street` is the key every generic `H` defaults to.
    pub fn current() -> Lookback {
        *LOOKBACK.get_or_init(|| Lookback::Street)
    }

    /// Sets the active lookback. Must be called before any encoding or table access. Panics if
    /// called twice with different values.
    pub fn init_lookback(lookback: Lookback) {
        if let Err(existing) = LOOKBACK.set(lookback) {
            assert_eq!(existing, lookback, "lookback already set to {existing:?}, cannot change to {lookback:?}");
        }
    }
}

impl std::fmt::Display for Lookback {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Street => write!(f, "street"),
            Self::Initiative => write!(f, "initiative"),
            Self::Summary => write!(f, "summary"),
            Self::Full => write!(f, "full"),
        }
    }
}
