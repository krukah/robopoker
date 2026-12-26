//! One subgame solve's output — refined policy and per-edge visit counts,
//! plus the (iterations / elapsed / regret) triple used for telemetry.
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::time::Duration;

use deuce::Street;
use kicker::Edge;
use mccfr::EdgeOf;
use mccfr::Harvest;
use mccfr::Harvested;
use mccfr::Reaped;
use mccfr::Solver;
use pokerkit::Chips;
use pokerkit::Probability;
use pokerkit::Utility;
use vitals::KeyValue;

use super::OnGrid;
use super::Tag;

pub struct Solved {
    iterations: usize,
    elapsed: Duration,
    /// `Σ_a max(0, R(info, a))` at the decision infoset (partition-summed for `world` / full
    /// variants).
    regret: Utility,
    policy: BTreeMap<Edge, Probability>,
    visits: BTreeMap<Edge, u64>,
    values: BTreeMap<Edge, Utility>,
}

impl Solved {
    /// Run the full solve pipeline: `spend` the deadline, `harvest` the result at `info`, and keep
    /// the edges a player can take. Every subgame brain ends here, whatever its solver wraps.
    pub fn run<S>(mut solver: S, info: S::Base, deadline: Duration) -> Self
    where
        S: Solver + Harvest,
        EdgeOf<S::Base>: OnGrid,
    {
        let spent = solver.spend(deadline);
        let harvest = solver.harvest(info);
        Self {
            iterations: spent.iterations(),
            elapsed: spent.elapsed(),
            regret: harvest.regret(),
            policy: Self::on_grid(&harvest, Reaped::policy),
            visits: Self::on_grid(&harvest, Reaped::visits),
            values: Self::on_grid(&harvest, Reaped::value),
        }
    }

    fn on_grid<E, V>(harvest: &Harvested<E>, read: impl Fn(&Reaped<E>) -> V) -> BTreeMap<Edge, V>
    where
        E: OnGrid + Copy,
    {
        harvest
            .iter()
            .filter_map(|reaped| reaped.edge().on_grid().map(|edge| (edge, read(reaped))))
            .collect()
    }

    pub fn iterations(&self) -> usize {
        self.iterations
    }

    pub fn elapsed(&self) -> Duration {
        self.elapsed
    }

    pub fn regret(&self) -> Utility {
        self.regret
    }

    pub fn policy(&self) -> &BTreeMap<Edge, Probability> {
        &self.policy
    }

    pub fn visits(&self) -> &BTreeMap<Edge, u64> {
        &self.visits
    }

    /// Each edge's mean value over the solve, on a scale shared only within this info set.
    pub fn values(&self) -> &BTreeMap<Edge, Utility> {
        &self.values
    }

    /// Emit the postflop solver-cell metrics + tracing. Called once per
    /// postflop decision after `solve` returns.
    pub fn emit_postflop(&self, tag: Tag, street: Street, pot: Chips, relative: Utility) {
        let labels = Solved::with_street(tag, street);
        let metrics = vitals::metrics::Handles::get();
        metrics.subgame_decisions().add(1, &labels);
        metrics.subgame_iterations().record(self.iterations() as u64, &labels);
        metrics
            .subgame_decision_ms()
            .record(self.elapsed().as_secs_f64() * 1000.0, &labels);
        metrics.subgame_relative_regret().record(f64::from(relative), &labels);
        tracing::debug!(
            variant = tag.label(),
            street = %street,
            iterations = self.iterations(),
            elapsed_ms = self.elapsed().as_millis() as u64,
            regret = f64::from(self.regret()),
            pot = i64::from(pot),
            relative = f64::from(relative),
            "subgame decision",
        );
    }

    /// The solve's policy, played as it stands, with telemetry on how far it moved off the
    /// `blueprint`.
    pub fn play(
        &self,
        blueprint: &BTreeMap<Edge, Probability>,
        tag: Tag,
        street: Street,
    ) -> BTreeMap<Edge, Probability> {
        let total = self.policy().values().sum::<Probability>().max(pokerkit::EPSILON);
        let played = self
            .policy()
            .iter()
            .map(|(e, p)| (*e, p / total))
            .collect::<BTreeMap<Edge, Probability>>();
        tracing::info_span!("subgame.extract", variant = tag.label()).in_scope(|| {
            Self::emit_verify(tag, blueprint, &played);
            Self::emit_extraction_stats(tag, street, blueprint, &played);
        });
        played
    }

    /// Diagnostic: log blueprint and subgame-refined policy side-by-side
    /// for a single postflop decision. Emitted at `trace!` — workspace
    /// default filter is `info,rbp=debug`, so this stays off in production
    /// until enabled with `RUST_LOG=parlor=trace`.
    fn emit_verify(tag: Tag, blueprint: &BTreeMap<Edge, Probability>, refined: &BTreeMap<Edge, Probability>) {
        let fmt = |m: &BTreeMap<Edge, Probability>| -> String {
            m.iter()
                .map(|(e, p)| format!("{e}={p:.3}"))
                .collect::<Vec<_>>()
                .join(" ")
        };
        tracing::trace!(
            variant = tag.label(),
            blueprint = %fmt(blueprint),
            refined = %fmt(refined),
            "VERIFY refined vs blueprint",
        );
    }

    /// Emit `subgame_policy_deviation` (L1 distance refined↔blueprint).
    fn emit_extraction_stats(
        tag: Tag,
        street: Street,
        blueprint: &BTreeMap<Edge, Probability>,
        refined: &BTreeMap<Edge, Probability>,
    ) {
        let labels = Solved::with_street(tag, street);
        let metrics = vitals::metrics::Handles::get();
        let edges = blueprint.keys().chain(refined.keys()).copied().collect::<BTreeSet<_>>();
        let l1 = edges
            .iter()
            .map(|e| {
                let b = blueprint.get(e).copied().unwrap_or(0.0);
                let r = refined.get(e).copied().unwrap_or(0.0);
                (b - r).abs()
            })
            .sum::<Probability>();
        metrics.subgame_policy_deviation().record(f64::from(l1), &labels);
    }
}

impl Solved {
    /// Subgame metric label set: `variant` + `street`. The cube axes
    /// (`depth`/`world`/`dirac`) are intentionally omitted — they are
    /// determined by `variant`, so emitting both triples Prometheus
    /// series count for no `PromQL` recoverability gain.
    fn with_street(tag: Tag, street: Street) -> [KeyValue; 2] {
        [
            KeyValue::new("variant", *tag.label()),
            KeyValue::new("street", street.to_string()),
        ]
    }
}
