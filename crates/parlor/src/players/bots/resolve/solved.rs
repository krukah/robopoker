//! One subgame solve's output — refined policy and per-edge visit counts,
//! plus the (iterations / elapsed / regret) triple used for telemetry.
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::time::Duration;

use deuce::Street;
use kicker::Action;
use kicker::Edge;
use mccfr::Harvest;
use mccfr::Solver;
use nlhe::NlheInfo;
use pokerkit::Chips;
use pokerkit::Probability;
use pokerkit::Utility;
use subgame::NestInfo;
use subgame::SubgameHyperParams;
use subgame::Wrap;
use vitals::KeyValue;

use super::Tag;

pub struct Solved {
    iterations: usize,
    elapsed: Duration,
    /// `Σ_a max(0, R(info, a))` at the decision infoset (partition-summed for `world` / full
    /// variants).
    regret: Utility,
    policy: BTreeMap<Edge, Probability>,
    visits: BTreeMap<Edge, u32>,
}

impl Solved {
    /// Run the full solve pipeline — `spend` the deadline, `harvest` the
    /// result at `info`, choice-filter, and assemble. The 3 subgame
    /// `Brain::solve` overrides differ only in which `adapt_*` they pass
    /// in; everything else collapses to one call here.
    pub fn run<S>(mut solver: S, info: NlheInfo, deadline: Duration) -> Self
    where
        S: Solver + Harvest<Base = NlheInfo>,
    {
        let (iterations, elapsed) = solver.spend(deadline);
        let harvest = solver.harvest(info);
        let policy = harvest
            .refined()
            .iter()
            .filter(|(e, _)| e.is_choice())
            .map(|(e, p)| (Edge::from(*e), *p))
            .collect();
        let visits = harvest
            .visits()
            .iter()
            .filter(|(e, _)| e.is_choice())
            .map(|(e, v)| (Edge::from(*e), *v))
            .collect();
        Self {
            iterations,
            elapsed,
            regret: harvest.regret(),
            policy,
            visits,
        }
    }

    /// Run pipeline for a nested (off-tree) solve. Same shape as [`Self::run`],
    /// but the solver harvests over the `Nest*` wrapper types: the base is
    /// `info.augmented()` — hero's node is a *descendant of the
    /// off-tree edge* — and the harvested `NestEdge`s are projected back to
    /// canonical `Edge`s (`OffTree` never appears among hero's own responses).
    pub fn run_nested<S>(mut solver: S, info: NlheInfo, deadline: Duration) -> Self
    where
        S: Solver + Harvest<Base = NestInfo<NlheInfo, Action>>,
    {
        let (iterations, elapsed) = solver.spend(deadline);
        let harvest = solver.harvest(info.augmented());
        let policy = harvest
            .refined()
            .iter()
            .filter_map(|(e, p)| e.game().map(|g| (Edge::from(g), *p)))
            .filter(|(e, _)| e.is_choice())
            .collect();
        let visits = harvest
            .visits()
            .iter()
            .filter_map(|(e, v)| e.game().map(|g| (Edge::from(g), *v)))
            .filter(|(e, _)| e.is_choice())
            .collect();
        Self {
            iterations,
            elapsed,
            regret: harvest.regret(),
            policy,
            visits,
        }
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

    pub fn visits(&self) -> &BTreeMap<Edge, u32> {
        &self.visits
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
            elapsed_ms = u64::try_from(self.elapsed().as_millis()).unwrap_or(u64::MAX),
            regret = f64::from(self.regret()),
            pot = i64::from(pot),
            relative = f64::from(relative),
            "subgame decision",
        );
    }

    /// Visits-blend `self.refined` against a `blueprint` prior, emit the
    /// extraction-side telemetry, and return the final policy. Wrapping
    /// the whole pipeline here keeps `Brain::distrib` a thin orchestrator.
    pub fn extract(
        &self,
        policy: &BTreeMap<Edge, Probability>,
        tag: Tag,
        street: Street,
    ) -> BTreeMap<Edge, Probability> {
        let total = self.visits().values().map(|&v| u64::from(v)).sum::<u64>();
        tracing::info_span!("subgame.extract", variant = tag.label(), total_visits = total).in_scope(|| {
            let blend = self.blend(policy);
            Self::emit_verify(tag, policy, &blend);
            Self::emit_extraction_stats(tag, street, policy, &blend, total);
            blend
        })
    }

    /// Nested-solve extraction (Modicum): adopt the re-solved policy directly.
    ///
    /// Unlike [`Self::extract`], this does **not** visits-blend against the `prior`.
    pub fn adopt_refined(
        &self,
        prior: &BTreeMap<Edge, Probability>,
        tag: Tag,
        street: Street,
    ) -> BTreeMap<Edge, Probability> {
        let total = self.policy().values().sum::<Probability>().max(pokerkit::EPSILON);
        let refined = self
            .policy()
            .iter()
            .map(|(e, p)| (*e, p / total))
            .collect::<BTreeMap<Edge, Probability>>();
        tracing::info_span!("subgame.extract", variant = tag.label()).in_scope(|| {
            Self::emit_verify(tag, prior, &refined);
            Self::emit_extraction_stats(
                tag,
                street,
                prior,
                &refined,
                self.visits().values().map(|&v| u64::from(v)).sum(),
            );
        });
        refined
    }

    /// Per-edge visits-weighted convex mix of `self.refined` and `blueprint`: `w(a) = v(a) /
    /// (v(a) + threshold)`, `π(a) = w·refined + (1-w)·blueprint`, then renormalised.
    #[allow(clippy::cast_precision_loss, reason = "visit counts stay far below 2^24")]
    fn blend(&self, policy: &BTreeMap<Edge, Probability>) -> BTreeMap<Edge, Probability> {
        let threshold = SubgameHyperParams::get().visit_threshold() as Probability;
        let edges = policy
            .keys()
            .chain(self.policy().keys())
            .copied()
            .collect::<BTreeSet<_>>();
        let raw = edges
            .into_iter()
            .map(|e| {
                let v = self.visits().get(&e).copied().unwrap_or(0) as Probability;
                let w = v / (v + threshold);
                let sg = self.policy().get(&e).copied().unwrap_or(0.0);
                let bp = policy.get(&e).copied().unwrap_or(0.0);
                (e, w * sg + (1.0 - w) * bp)
            })
            .collect::<Vec<_>>();
        let total = raw.iter().map(|(_, p)| p).sum::<Probability>().max(pokerkit::EPSILON);
        raw.into_iter().map(|(e, p)| (e, p / total)).collect()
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
        _total_visits: u64,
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
