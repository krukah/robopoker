//! The `--variants` argument, parsed.

use pokerkit::Variant;
use std::io::Write;

/// Which bots play, and how many sessions each one gets.
///
/// A blueprint lookup returns instantly and wants one session. A searching variant already
/// grows its trees across every core, so more sessions mean fewer iterations per decision.
pub struct Lineup(Vec<(Variant, usize)>);

impl Lineup {
    /// Parse a comma-separated variant list, deduping by label. Prints usage
    /// and exits on an unknown token, an empty list, or a malformed `*N` —
    /// this runs at binary startup, where failing fast beats a container that
    /// burns an hour playing the wrong bot.
    pub fn parse(raw: &str, default: usize) -> Self {
        let mut lineup = Vec::<(Variant, usize)>::new();
        for token in raw.split(',').map(str::trim).filter(|t| !t.is_empty()) {
            let (token, sessions) = Self::split(token);
            match Variant::parse(token) {
                None => Self::usage(&format!("unknown variant: {token}")),
                Some(v) if lineup.iter().any(|(seen, _)| seen.label() == v.label()) => {}
                Some(v) => lineup.push((v, sessions.unwrap_or(default).max(1))),
            }
        }
        if lineup.is_empty() {
            Self::usage("no variants given");
        }
        Self(lineup)
    }

    /// One entry per session to spawn, paired with its index within the
    /// variant so log spans can tell concurrent sessions apart.
    pub fn sessions(&self) -> impl Iterator<Item = (Variant, usize)> + '_ {
        self.0.iter().flat_map(|&(v, n)| (0..n).map(move |i| (v, i)))
    }

    /// Whether any variant needs the blueprint hydrated into memory — `fish`
    /// alone doesn't, and hydration is minutes of startup.
    pub fn hydrates(&self) -> bool {
        self.0.iter().any(|(v, _)| v.bot().is_some())
    }

    /// Split a trailing `*N` session override off a variant token.
    fn split(token: &str) -> (&str, Option<usize>) {
        match token.rsplit_once('*') {
            None => (token, None),
            Some((variant, count)) => match count.parse::<usize>() {
                Ok(n) if n >= 1 => (variant, Some(n)),
                _ => Self::usage(&format!("invalid session count (expected `*N` with N>=1): {token}")),
            },
        }
    }

    /// Print the variant grammar and exit.
    fn usage(complaint: &str) -> ! {
        writeln!(
            std::io::stderr().lock(),
            "{complaint}\n\
             usage: --variants=a,b,c [--hands N] [--continuous] [--throttle N] [--sessions N]\n       \
             variants: {}\n       \
             (`search` re-solves as it plays; `+dirac` plays its likeliest action)\n       \
             per-variant session override: trailing `*N` on a token\n         \
             example: blueprint*1,search*4\n       \
             --sessions: default session count when no `*N` suffix is given (default 1).\n                   \
             set to task vCPU count to saturate CPU during CFR think.",
            Variant::all().map(Variant::label).collect::<Vec<_>>().join(" | "),
        )
        .expect("stderr");
        std::process::exit(1);
    }
}

impl std::fmt::Display for Lineup {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            self.0
                .iter()
                .map(|(v, n)| format!("{}*{}", v.label(), n))
                .collect::<Vec<String>>()
                .join(",")
        )
    }
}
