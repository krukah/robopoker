//! Per-case evaluation: build typed inputs, call `Ops::policy`, compare
//! to the case's expected tolerance.
//!
//! Generic over an `Ops` impl so the same code serves the CLI binary
//! (direct DB) and HTTP handlers (server-side wrap).
use super::*;

use crate::*;
use crate::{Case, Direction, Expect, TestKind};
use futures::StreamExt;
use kicker::{ApiGridUsage, ApiStrategy, Edge, Recall};

/// Namespace for the evaluate routines.
pub struct Evaluate;

impl Evaluate {
    /// Below this, a hand all but never plays its own way into a spot, and an equilibrium
    /// says nothing about what it does there.
    const REACH: f32 = 0.05;

    /// Policy lookups a range case keeps in flight at once.
    const FLIGHT: usize = 32;

    /// `usage` is the blueprint's grid usage, fetched once per run when any case reads it.
    pub async fn evaluate<O>(ops: &O, catalog: &Catalog<'_>, case: &Case, usage: Option<&[ApiGridUsage]>) -> Outcome
    where
        O: Ops,
    {
        let guarded = !matches!(case.kind(), TestKind::Range | TestKind::Usage);
        if guarded && let Some(skip) = Evaluate::offpath(ops, catalog, case).await {
            return skip;
        }
        match case.kind() {
            TestKind::Single | TestKind::Exists => Evaluate::evaluate_single(ops, catalog, case).await,
            TestKind::PairDiff => Evaluate::evaluate_pair_diff(ops, catalog, case).await,
            TestKind::Monotonic => Evaluate::evaluate_monotonic(ops, catalog, case).await,
            TestKind::Gap => Evaluate::evaluate_gap(ops, catalog, case).await,
            TestKind::Range => Evaluate::evaluate_range(ops, catalog, case).await,
            TestKind::Usage => Evaluate::evaluate_usage(catalog, case, usage),
        }
    }

    /// Every state a combo-level case reads, as (label, hand, history).
    fn states(case: &Case) -> Vec<(String, String, String)> {
        Evaluate::points(case).unwrap_or_else(|| {
            case.hand()
                .map_or_default(|h| vec![(h.to_string(), h.to_string(), case.history().to_string())])
        })
    }

    /// A case is skipped when any state it reads is one its hand never plays into, and fails
    /// loudly when its reach cannot be computed: a guard that swallows its own errors guards
    /// nothing. An unknown hand ref is left for the evaluator to report.
    async fn offpath<O>(ops: &O, catalog: &Catalog<'_>, case: &Case) -> Option<Outcome>
    where
        O: Ops,
    {
        let mk = |status, detail| Outcome {
            case: case.clone(),
            status,
            detail,
            observed: vec![],
        };
        for (label, hand, history) in Evaluate::states(case) {
            let Ok(def) = catalog.hand(&hand) else {
                return None;
            };
            match Evaluate::reach(ops, catalog, def.cards(), &history).await {
                Ok(Some(reach)) if reach < Evaluate::REACH => {
                    return Some(mk(
                        Status::Skip,
                        format!(
                            "off-path: {label} reaches {} (< {})",
                            Evaluate::fmt_pct(Some(reach)),
                            Evaluate::fmt_pct(Some(Evaluate::REACH))
                        ),
                    ));
                }
                Err(e) => return Some(mk(Status::Error, format!("reach of {label}: {e}"))),
                Ok(_) => {}
            }
        }
        None
    }

    /// How often a holding plays its own way into a history: the product, over each decision
    /// on the line that belongs to the point of view, of the probability of the action taken.
    /// The opponent's decisions do not depend on these cards and are left out. `None` when a
    /// decision on the way has no policy.
    async fn reach<O>(
        ops: &O,
        catalog: &Catalog<'_>,
        cards: &str,
        history: &str,
    ) -> Result<Option<f32>, EvaluateError<O::Error>>
    where
        O: Ops,
    {
        let actions = Catalog::actions(catalog, history)?;
        let mut reach = 1.0;
        for (i, action) in actions.into_iter().enumerate() {
            let witness = Catalog::assemble(catalog, cards, history, i)?;
            if witness.head().turn() != witness.turn() {
                continue;
            }
            let edge = witness.head().approximate(action, witness.aggression());
            match ops
                .policy(witness)
                .await
                .map_err(EvaluateError::Ops)?
                .as_ref()
                .and_then(|s| Evaluate::edge_prob(s, edge))
            {
                Some(p) => reach *= p,
                None => return Ok(None),
            }
        }
        Ok(Some(reach))
    }

    /// Pass or fail one probability against a case's bounds, and say so.
    fn judge(expect: &Expect, prob: f32) -> (Status, String) {
        let pct = |p| Evaluate::fmt_pct(Some(p));
        match (expect.acceptable_max(), expect.acceptable_min()) {
            (Some(max), _) if prob > max => (Status::Fail, format!("{} > {}", pct(prob), pct(max))),
            (_, Some(min)) if prob < min => (Status::Fail, format!("{} < {}", pct(prob), pct(min))),
            (Some(max), Some(min)) => (Status::Pass, format!("{} (in [{}, {}])", pct(prob), pct(min), pct(max))),
            (Some(max), None) => (Status::Pass, format!("{} (≤{})", pct(prob), pct(max))),
            (None, Some(min)) => (Status::Pass, format!("{} (≥{})", pct(prob), pct(min))),
            (None, None) => (Status::Pass, format!("{} (no bound)", pct(prob))),
        }
    }

    /// A whole range at one spot: every holding the board leaves, weighted by how often it
    /// plays its own way there, averaged on one edge. Hundreds of combos across many buckets,
    /// so it does not flap the way one combo near its bar does.
    async fn evaluate_range<O>(ops: &O, catalog: &Catalog<'_>, case: &Case) -> Outcome
    where
        O: Ops,
    {
        let mk = |status, detail| Outcome {
            case: case.clone(),
            status,
            detail,
            observed: vec![],
        };
        let edge = match Catalog::parse_edge(case.edge()) {
            Ok(edge) => edge,
            Err(e) => return mk(Status::Error, format!("{e}")),
        };
        let combos = match Catalog::combos(catalog, case.history()) {
            Ok(combos) => combos,
            Err(e) => return mk(Status::Error, format!("{e}")),
        };
        let weighed = futures::stream::iter(&combos)
            .map(|cards| Evaluate::weigh(ops, catalog, cards, case.history(), edge))
            .buffer_unordered(Evaluate::FLIGHT)
            .collect::<Vec<Result<Option<(f32, f32)>, EvaluateError<O::Error>>>>()
            .await
            .into_iter()
            .collect::<Result<Vec<_>, _>>();
        let weighed = match weighed {
            Ok(weighed) => weighed,
            Err(e) => return mk(Status::Error, format!("{e}")),
        };
        let missing = weighed.iter().map(Option::is_none).map(usize::from).sum::<usize>();
        let (mass, hits) = weighed
            .iter()
            .flatten()
            .fold((0.0, 0.0), |(mass, hits), (reach, p)| (mass + reach, hits + reach * p));
        if mass <= 0.0 {
            return mk(Status::Skip, "no combo reaches this spot".into());
        }
        let (status, detail) = Evaluate::judge(&Evaluate::merged_expect(catalog, case), hits / mass);
        let tail = match missing {
            0 => format!(" over {} combos", combos.len()),
            n => format!(" over {} combos, {n} without a policy", combos.len()),
        };
        mk(status, detail + &tail)
    }

    /// One holding's reach into a spot and its probability on `edge` there. A holding that
    /// never arrives costs no lookup at the spot itself.
    async fn weigh<O>(
        ops: &O,
        catalog: &Catalog<'_>,
        cards: &str,
        history: &str,
        edge: Edge,
    ) -> Result<Option<(f32, f32)>, EvaluateError<O::Error>>
    where
        O: Ops,
    {
        let Some(reach) = Evaluate::reach(ops, catalog, cards, history).await? else {
            return Ok(None);
        };
        if reach <= 0.0 {
            return Ok(Some((0.0, 0.0)));
        }
        let len = Catalog::actions(catalog, history)?.len();
        let witness = Catalog::assemble(catalog, cards, history, len)?;
        Ok(ops
            .policy(witness)
            .await
            .map_err(EvaluateError::Ops)?
            .as_ref()
            .and_then(|s| Evaluate::edge_prob(s, edge))
            .map(|p| (reach, p)))
    }

    /// How much a grid slot is used on a street, visit-weighted over every decision that
    /// offers it. A menu-hygiene check, not an equilibrium claim: a slot nobody plays is tree
    /// the solver pays for and never uses.
    fn evaluate_usage(catalog: &Catalog<'_>, case: &Case, usage: Option<&[ApiGridUsage]>) -> Outcome {
        let mk = |status, detail| Outcome {
            case: case.clone(),
            status,
            detail,
            observed: vec![],
        };
        let Some(rows) = usage else {
            return mk(Status::Error, "grid usage unavailable".into());
        };
        let Some(street) = case.street() else {
            return mk(Status::Error, "usage kind requires `street`".into());
        };
        let edge = match Catalog::parse_edge(case.edge()) {
            Ok(edge) => edge,
            Err(e) => return mk(Status::Error, format!("{e}")),
        };
        let row = rows
            .iter()
            .filter(|r| r.street() == street)
            .find(|r| Catalog::parse_edge(r.edge()).is_ok_and(|e| e == edge));
        match row {
            None => mk(Status::Fail, format!("`{}` is never offered on the {street}", case.edge())),
            Some(row) => {
                let (status, detail) = Evaluate::judge(&Evaluate::merged_expect(catalog, case), row.weighted_freq());
                mk(status, detail)
            }
        }
    }

    /// The states a multi-state case reads, in order, as (label, hand, history): N hands at
    /// one history, or one hand across N histories.
    fn points(case: &Case) -> Option<Vec<(String, String, String)>> {
        match (case.hands(), case.histories(), case.hand()) {
            (Some(hs), None, _) if hs.len() >= 2 => Some(
                hs.iter()
                    .map(|h| (h.clone(), h.clone(), case.history().to_string()))
                    .collect(),
            ),
            (None, Some(hs), Some(hand)) if hs.len() >= 2 => Some(
                hs.iter()
                    .map(|h| (h.rsplit('.').next().unwrap_or(h).into(), hand.to_string(), h.clone()))
                    .collect(),
            ),
            _ => None,
        }
    }

    /// Each point's edge probability, stopping at the first lookup that errors.
    async fn observe<O>(
        ops: &O,
        catalog: &Catalog<'_>,
        points: &[(String, String, String)],
        edge: &str,
    ) -> Result<Vec<(String, Option<f32>)>, (EvaluateError<O::Error>, Vec<(String, Option<f32>)>)>
    where
        O: Ops,
    {
        let mut observed = Vec::with_capacity(points.len());
        for (label, hand_ref, history_ref) in points {
            match Evaluate::lookup_prob(ops, catalog, hand_ref, history_ref, edge).await {
                Ok(prob) => observed.push((label.clone(), prob)),
                Err(e) => return Err((e, observed)),
            }
        }
        Ok(observed)
    }

    fn merged_expect(catalog: &Catalog, case: &Case) -> Expect {
        Expect::merged(catalog.category_default(case.category()), case.expect())
    }

    fn fmt_pct(p: Option<f32>) -> String {
        match p {
            Some(v) => format!("{:.1}%", v * 100.0),
            None => "—".to_string(),
        }
    }

    fn edge_prob(strategy: &ApiStrategy, edge: Edge) -> Option<f32> {
        let total = strategy
            .accumulated()
            .values()
            .copied()
            .filter(|&v| v > 0.0)
            .sum::<f32>();
        if total <= 0.0 {
            return None;
        }
        let raw = strategy.accumulated().get(&edge).copied().unwrap_or(0.0).max(0.0);
        Some(raw / total)
    }

    async fn lookup_prob<O>(
        ops: &O,
        catalog: &Catalog<'_>,
        hand_ref: &str,
        history_ref: &str,
        edge_str: &str,
    ) -> Result<Option<f32>, EvaluateError<O::Error>>
    where
        O: Ops,
    {
        let witness = Catalog::build_witness(catalog, hand_ref, history_ref)?;
        let edge = Catalog::parse_edge(edge_str)?;
        let strategy = ops.policy(witness).await.map_err(EvaluateError::Ops)?;
        Ok(strategy.as_ref().and_then(|s| Evaluate::edge_prob(s, edge)))
    }

    async fn evaluate_single<O>(ops: &O, catalog: &Catalog<'_>, case: &Case) -> Outcome
    where
        O: Ops,
    {
        let outcome = |status: Status, detail: String, observed: Vec<(String, Option<f32>)>| Outcome {
            case: case.clone(),
            status,
            detail,
            observed,
        };
        let Some(hand_ref) = case.hand() else {
            return outcome(Status::Error, "single/exists kind requires `hand` field".into(), vec![]);
        };
        let prob = match Evaluate::lookup_prob(ops, catalog, hand_ref, case.history(), case.edge()).await {
            Ok(p) => p,
            Err(e) => return outcome(Status::Error, format!("{e}"), vec![]),
        };
        let observed = vec![(hand_ref.to_string(), prob)];
        let Some(prob) = prob else {
            return outcome(Status::Skip, "no policy (state unvisited / empty blueprint)".into(), observed);
        };
        let (status, detail) = Evaluate::judge(&Evaluate::merged_expect(catalog, case), prob);
        outcome(status, detail, observed)
    }

    async fn evaluate_pair_diff<O>(ops: &O, catalog: &Catalog<'_>, case: &Case) -> Outcome
    where
        O: Ops,
    {
        let mk = |status, detail, observed| Outcome {
            case: case.clone(),
            status,
            detail,
            observed,
        };
        let Some(hands) = case.hands() else {
            return mk(Status::Error, "pair_diff requires `hands` (length 2)".into(), vec![]);
        };
        if hands.len() != 2 {
            return mk(Status::Error, format!("pair_diff requires exactly 2 hands, got {}", hands.len()), vec![]);
        }
        let mut observed = Vec::with_capacity(2);
        for h in hands {
            let prob = match Evaluate::lookup_prob(ops, catalog, h, case.history(), case.edge()).await {
                Ok(p) => p,
                Err(e) => return mk(Status::Error, format!("{e}"), observed.clone()),
            };
            observed.push((h.clone(), prob));
        }
        let missing = observed
            .iter()
            .filter(|(_, p)| p.is_none())
            .map(|(l, _)| l.clone())
            .collect::<Vec<String>>();
        if !missing.is_empty() {
            return mk(Status::Skip, format!("missing data: {}", missing.join(", ")), observed);
        }
        let a = observed[0].1.unwrap();
        let b = observed[1].1.unwrap();
        let diff = (a - b).abs();
        let expect = Evaluate::merged_expect(catalog, case);
        let Some(bound) = expect.max_abs_diff() else {
            return mk(Status::Error, "pair_diff missing max_abs_diff".into(), observed);
        };
        let obs_str = format!(
            "{}={}  {}={}",
            observed[0].0,
            Evaluate::fmt_pct(observed[0].1),
            observed[1].0,
            Evaluate::fmt_pct(observed[1].1)
        );
        if diff > bound {
            return mk(
                Status::Fail,
                format!("|Δ|={} > {} ({obs_str})", Evaluate::fmt_pct(Some(diff)), Evaluate::fmt_pct(Some(bound))),
                observed,
            );
        }
        mk(
            Status::Pass,
            format!("|Δ|={} ≤ {} ({obs_str})", Evaluate::fmt_pct(Some(diff)), Evaluate::fmt_pct(Some(bound))),
            observed,
        )
    }

    async fn evaluate_monotonic<O>(ops: &O, catalog: &Catalog<'_>, case: &Case) -> Outcome
    where
        O: Ops,
    {
        let mk = |status, detail, observed| Outcome {
            case: case.clone(),
            status,
            detail,
            observed,
        };
        let Some(points) = Evaluate::points(case) else {
            return mk(
                Status::Error,
                "monotonic needs `hands[≥2]` with `history`, or `hand` with `histories[≥2]`".into(),
                vec![],
            );
        };
        let observed = match Evaluate::observe(ops, catalog, &points, case.edge()).await {
            Ok(observed) => observed,
            Err((e, observed)) => return mk(Status::Error, format!("{e}"), observed),
        };
        let missing = observed
            .iter()
            .filter(|(_, p)| p.is_none())
            .map(|(l, _)| l.clone())
            .collect::<Vec<String>>();
        if !missing.is_empty() {
            return mk(Status::Skip, format!("missing data: {}", missing.join(", ")), observed);
        }
        let probs = observed.iter().map(|(_, p)| p.unwrap()).collect::<Vec<f32>>();
        let expect = Evaluate::merged_expect(catalog, case);
        let direction = expect.direction().unwrap_or(Direction::Increasing);
        let eps = 1e-6_f32;
        let monotonic = match direction {
            Direction::Increasing => probs.windows(2).all(|w| w[0] <= w[1] + eps),
            Direction::Decreasing => probs.windows(2).all(|w| w[0] >= w[1] - eps),
        };
        let dir_label = match direction {
            Direction::Increasing => "increasing",
            Direction::Decreasing => "decreasing",
        };
        let obs_str = observed
            .iter()
            .map(|(l, p)| format!("{l}={}", Evaluate::fmt_pct(*p)))
            .collect::<Vec<_>>()
            .join(" → ");
        if !monotonic {
            return mk(Status::Fail, format!("non-monotonic ({dir_label}): {obs_str}"), observed);
        }
        mk(Status::Pass, format!("monotonic {dir_label}: {obs_str}"), observed)
    }

    /// Two states whose edge probabilities must part by at least `min_gap`, the second above
    /// the first. Equal frequencies fail: that is what two pooled lines look like.
    async fn evaluate_gap<O>(ops: &O, catalog: &Catalog<'_>, case: &Case) -> Outcome
    where
        O: Ops,
    {
        let mk = |status, detail, observed| Outcome {
            case: case.clone(),
            status,
            detail,
            observed,
        };
        let Some(points) = Evaluate::points(case).filter(|p| p.len() == 2) else {
            return mk(
                Status::Error,
                "gap needs `hands[2]` with `history`, or `hand` with `histories[2]`".into(),
                vec![],
            );
        };
        let observed = match Evaluate::observe(ops, catalog, &points, case.edge()).await {
            Ok(observed) => observed,
            Err((e, observed)) => return mk(Status::Error, format!("{e}"), observed),
        };
        let Some(bound) = Evaluate::merged_expect(catalog, case).min_gap() else {
            return mk(Status::Error, "gap missing min_gap".into(), observed);
        };
        let (Some(low), Some(high)) = (observed[0].1, observed[1].1) else {
            let missing = observed
                .iter()
                .filter(|(_, p)| p.is_none())
                .map(|(l, _)| l.clone())
                .collect::<Vec<String>>();
            return mk(Status::Skip, format!("missing data: {}", missing.join(", ")), observed);
        };
        let detail = format!(
            "Δ={} vs ≥{} ({}={} → {}={})",
            Evaluate::fmt_pct(Some(high - low)),
            Evaluate::fmt_pct(Some(bound)),
            observed[0].0,
            Evaluate::fmt_pct(Some(low)),
            observed[1].0,
            Evaluate::fmt_pct(Some(high)),
        );
        let status = if high - low >= bound { Status::Pass } else { Status::Fail };
        mk(status, detail, observed)
    }
}
