//! Smoke-test the Tier 3 rollout against the real corpus, with no database.
//!
//! [`Ledger`] normally scores a hydrated blueprint, which needs credentials the plumbing itself
//! does not.

use kicker::Edge;
use kicker::Recall;
use kicker::Witness;
use phh::Ledger;
use phh::Oracle;
use phh::Policy;
use std::io::Write;

/// Checks when it can and calls when it cannot. Enough to drive a rollout to a
/// terminal node without a blueprint.
struct Passive;

impl Oracle for Passive {
    fn policy(&self, witness: &Witness) -> Policy {
        [(if witness.head().may_check() { Edge::Check } else { Edge::Call }, 1.0)]
            .into_iter()
            .collect()
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let data = std::env::var("PHH_DATA").unwrap_or_else(|_| "../phh-dataset/data/pluribus".to_string());
    let records = phh::Parse::load_dir(std::path::Path::new(&data))?;
    let spots = phh::Spot::harvest(&records, Some("Pluribus"), false);
    let mut out = std::io::stdout().lock();
    writeln!(out, "{} hands, {} spots", records.len(), spots.len())?;
    let ledger = spots
        .iter()
        .filter_map(|spot| phh::Duel::play(&Passive, spot, &phh::Duel::worlds(spot, 8, 0), 0))
        .collect::<Ledger>();
    writeln!(
        out,
        "scored {} of {} spots over {} rollouts, {} misses",
        ledger.n(),
        spots.len(),
        ledger.worlds(),
        ledger.misses(),
    )?;
    writeln!(out, "delta {:+.4} bb ± {:.4} (t {:+.2})", ledger.delta(), ledger.stderr(), ledger.t())?;
    for (edge, n, delta) in ledger.by_edge() {
        writeln!(out, "  {edge:<8} n={n:<6} delta {delta:+.4}")?;
    }
    if ledger.n() == 0 {
        return Err("no spot in the corpus produced a rollout".into());
    }
    if ledger.misses() != 0 {
        return Err("a passive strategy has an opinion everywhere".into());
    }
    Ok(())
}
