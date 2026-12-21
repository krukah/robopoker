use crate::BlueprintUse;
use crate::PortalError;
use crate::PortalQuery;
use daybook::*;
use kicker::*;
use nlhe::*;
use parlor::Solved;
use std::collections::HashMap;
use std::future::Future;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::OnceLock;
use std::time::Duration;
use tokio_postgres::Client;

/// Default per-decision deadline for runtime subgame solvers in
/// analysis mode. Picked to feel responsive while still letting the
/// solver converge on common spots; clients may parameterize it later
/// (e.g. a "give it longer" knob in the panel).
const DEFAULT_SOLVE_DEADLINE_MS: u64 = 1000;

/// Toggle for the (Witness, Kind) → `ApiSolved` cache. False initially —
/// the user wants to observe variance across re-runs of the stochastic
/// solvers. Flip to `true` to start memoizing identical requests.
const CACHE_ENABLED: bool = false;

pub struct StrategyAPI {
    client: Arc<Client>,
    blueprint: Option<&'static nlhe::Flagship>,
}

impl StrategyAPI {
    pub fn new(client: Arc<Client>) -> Self {
        Self {
            client,
            blueprint: None,
        }
    }

    #[must_use]
    pub fn with_blueprint(self, blueprint: Option<&'static nlhe::Flagship>) -> Self {
        Self { blueprint, ..self }
    }

    fn client(&self) -> &Arc<Client> {
        &self.client
    }

    fn blueprint(&self) -> Option<&'static nlhe::Flagship> {
        self.blueprint
    }

    pub async fn policy(&self, recall: Witness) -> Result<Option<ApiStrategy>, PortalError> {
        let recall = recall.validate()?;
        Ok(nlhe::Lookup::lookup(self.client(), &recall)
            .await
            .map(|s| StrategyAPI::api_strategy_from(&s, &recall)))
    }

    /// Blueprint policy over every private holding at the live decision.
    /// This is intentionally an in-memory projection: it shares the hydrated
    /// encoder/profile behind range posteriors and avoids 1,326 round trips.
    pub fn strategies(&self, recall: Witness) -> Result<ApiStrategyRange, PortalError> {
        let recall = recall.validate_observation()?;
        let blueprint = self
            .blueprint()
            .ok_or(PortalError::NoBlueprint(BlueprintUse::StrategyRange))?;
        Ok(ApiStrategyRange {
            entries: blueprint
                .strategies(&recall)
                .into_iter()
                .map(|(obs, policy)| ApiStrategyRangeEntry { obs, policy })
                .collect(),
        })
    }

    /// Runs a depth-limited subgame solve from the recall's current
    /// decision and returns the refined policy as an [`ApiSolved`]
    /// envelope. Expensive (seconds-scale); memoized via `cache_or`
    /// keyed by `(Witness, Kind::Depth)`.
    pub async fn solve_depth(&self, recall: Witness) -> Result<ApiSolved, PortalError> {
        self.solve(recall, Kind::Depth).await
    }

    /// Runs a safe (world-partitioned) subgame solve to terminal nodes.
    pub async fn solve_world(&self, recall: Witness) -> Result<ApiSolved, PortalError> {
        self.solve(recall, Kind::World).await
    }

    /// Runs a combined safe + depth-limited subgame solve.
    pub async fn solve_full(&self, recall: Witness) -> Result<ApiSolved, PortalError> {
        self.solve(recall, Kind::Full).await
    }

    /// Common dispatch for the three subgame solvers. Validates the
    /// witness, requires an in-memory blueprint, runs the solve on a
    /// blocking thread, and wraps the result in an `ApiSolved`. The
    /// `Kind` selects which `flagship.adapt_*` is invoked.
    async fn solve(&self, recall: Witness, kind: Kind) -> Result<ApiSolved, PortalError> {
        let recall = recall.validate()?;
        let blueprint = self
            .blueprint()
            .ok_or(PortalError::NoBlueprint(BlueprintUse::SubgameSolve))?;
        let key = (recall.clone(), kind);
        Ok(StrategyAPI::cache_or(key, || async move {
            let recall_inner = recall.clone();
            tokio::task::spawn_blocking(move || StrategyAPI::run_solve(blueprint, &recall_inner, kind))
                .await
                .expect("solve task panicked")
        })
        .await)
    }

    /// Opponent's hole-card-level posterior range from hero's POV.
    pub fn range(&self, recall: Witness) -> Result<ApiOpponentRange, PortalError> {
        self.posterior(recall, nlhe::NlheTurn::opponent)
    }

    /// Hero's hole-card-level **signalled** range — the posterior an
    /// opponent could form over hero's hand from hero's observed action
    /// history. Same response shape as [`Self::range`]; only the subject
    /// seat differs.
    pub fn signalled(&self, recall: Witness) -> Result<ApiOpponentRange, PortalError> {
        self.posterior(recall, nlhe::NlheTurn::narrator)
    }

    /// Common shape for `/strategy/range` and `/strategy/signalled`: validate the witness,
    /// require an in-memory blueprint, and project the subject's `(observation, probability)`
    fn posterior<F>(&self, recall: Witness, subject: F) -> Result<ApiOpponentRange, PortalError>
    where
        F: Fn(&Witness) -> nlhe::NlheTurn,
    {
        let recall = recall.validate_observation()?;
        let blueprint = self
            .blueprint()
            .ok_or(PortalError::NoBlueprint(BlueprintUse::Posterior))?;
        let subject = subject(&recall);
        Ok(ApiOpponentRange {
            decisions: blueprint.decisions(&recall, subject),
            entries: blueprint
                .observations(&recall, subject)
                .into_iter()
                .map(|(obs, weight)| ApiRangeEntry { obs, weight })
                .collect(),
        })
    }

    /// Aggregate per-(street, edge) strategy frequency across the entire blueprint. Expensive —
    /// full table scan with a window function. Use sparingly; intended for diagnostics, not
    /// real-time UI.
    ///
    /// one weight per decision point. Treats rare and common decisions equally, so the long-
    /// tail of low-visit nodes dominates.
    pub async fn grid_usage(&self) -> Result<Vec<ApiGridUsage>, PortalError> {
        static SQL: OnceLock<&str> = OnceLock::<&str>::new();
        let sql = *SQL.get_or_init(|| {
            daybook::Pool::leaked(format!(
                "WITH per_decision AS ( \
                   SELECT present, edge, weight, \
                          SUM(weight) OVER (PARTITION BY past, present, choices) AS dec_total \
                   FROM   {} \
                 ) \
                 SELECT (present::int >> 8)::SMALLINT AS street, \
                        edge, \
                        AVG(weight / NULLIF(dec_total, 0))::REAL AS avg_freq, \
                        (SUM(weight) / NULLIF(SUM(dec_total), 0))::REAL AS weighted_freq, \
                        COUNT(*) AS n_decisions_with_edge, \
                        COUNT(*) FILTER (WHERE weight / NULLIF(dec_total, 0) > 0.5) AS n_dominant \
                 FROM   per_decision \
                 GROUP  BY street, edge \
                 ORDER  BY street, avg_freq DESC",
                blueprint()
            ))
        });
        let rows = self
            .client()
            .query(sql, &[])
            .await
            .map_err(PortalError::query(PortalQuery::GridUsage))?;
        Ok(rows
            .into_iter()
            .map(|r| ApiGridUsage {
                street: StrategyAPI::street_name(r.get::<_, i16>(0)).to_string(),
                edge: format!("{}", r.get::<_, Edge>(1)),
                avg_freq: r.get::<_, f32>(2),
                weighted_freq: r.get::<_, f32>(3),
                n_decisions_with_edge: r.get::<_, i64>(4),
                n_dominant: r.get::<_, i64>(5),
            })
            .collect())
    }
}

impl StrategyAPI {
    fn cache() -> &'static Mutex<HashMap<(Witness, Kind), ApiSolved>> {
        static CACHE: OnceLock<Mutex<HashMap<(Witness, Kind), ApiSolved>>> = OnceLock::new();
        CACHE.get_or_init(|| Mutex::new(HashMap::new()))
    }

    /// Memoization wrapper for expensive solves. With `CACHE_ENABLED=false`
    /// it's a no-op pass-through — every call re-runs `compute`. When the
    /// flag flips, identical `(Witness, Kind)` keys hit the cache directly
    /// without re-running the solver.
    async fn cache_or<F, Fut>(key: (Witness, Kind), compute: F) -> ApiSolved
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = ApiSolved>,
    {
        if !CACHE_ENABLED {
            return compute().await;
        }
        if let Some(hit) = StrategyAPI::cache().lock().unwrap().get(&key).cloned() {
            return hit;
        }
        let result = compute().await;
        StrategyAPI::cache().lock().unwrap().insert(key, result.clone());
        result
    }

    fn api_strategy_from(strategy: &Strategy, recall: &Witness) -> ApiStrategy {
        ApiStrategy {
            history: strategy.info().subgame(),
            present: Abstraction::from(strategy.info().bucket()),
            choices: strategy.info().choices(),
            field: strategy.info().field(),
            spr: recall.head().geometry().tag(),
            accumulated: strategy.accumulated().clone(),
            visits: strategy.visits().clone(),
            payoff: strategy.payoff(),
        }
    }

    fn street_name(s: i16) -> &'static str {
        match s {
            0 => "preflop",
            1 => "flop",
            2 => "turn",
            3 => "river",
            _ => "unknown",
        }
    }

    /// Runs the solver for `kind` synchronously and assembles the
    /// `ApiSolved` envelope. Pulled out so [`StrategyAPI::solve`] can run
    /// it in a blocking thread without straddling the `Nlhe` borrow
    /// across an `await`.
    fn run_solve(blueprint: &'static Flagship, recall: &Witness, kind: Kind) -> ApiSolved {
        let info = NlheInfo::from((recall, blueprint.encoder().abstraction(&recall.seen())));
        let deadline = Duration::from_millis(DEFAULT_SOLVE_DEADLINE_MS);
        let solved = match kind {
            Kind::Depth => Solved::run(blueprint.adapt_leaf(recall), info, deadline),
            Kind::World => Solved::run(blueprint.adapt_safe(recall), info, deadline),
            Kind::Full => Solved::run(blueprint.adapt_full(recall), info, deadline),
            Kind::Blueprint => unreachable!("Kind::Blueprint goes through the lookup path, not solve"),
        };
        let policy = ApiStrategy {
            history: info.subgame(),
            present: Abstraction::from(info.bucket()),
            choices: info.choices(),
            field: info.field(),
            spr: recall.head().geometry().tag(),
            accumulated: solved.policy().clone(),
            visits: solved.visits().clone(),
            payoff: 0.0,
        };
        ApiSolved {
            kind,
            policy,
            iterations: u32::try_from(solved.iterations()).unwrap_or(u32::MAX),
            elapsed_ms: u32::try_from(solved.elapsed().as_millis()).unwrap_or(u32::MAX),
        }
    }
}
