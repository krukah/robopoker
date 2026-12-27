use super::*;
use daybook::*;
use kicker::*;
use mccfr::Diary;
use mccfr::Scored;
use nlhe::*;
use std::collections::HashMap;
use std::future::Future;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::OnceLock;
use std::time::Duration;
use subgame::Seed;
use tokio_postgres::Client;

/// Default per-decision deadline for runtime subgame solvers in
/// analysis mode. Picked to feel responsive while still letting the
/// solver converge on common spots; clients may parameterize it later
/// (e.g. a "give it longer" knob in the panel).
const DEFAULT_SOLVE_DEADLINE_MS: u64 = 1000;

/// Whether to answer a repeated request from the last solve. Off, so that asking again shows how
/// much solves of one spot vary.
const CACHE_ENABLED: bool = false;

pub struct StrategyAPI {
    client: Arc<Client>,
    blueprint: Option<&'static dyn parlor::Model>,
}

impl StrategyAPI {
    pub fn new(client: Arc<Client>) -> Self {
        Self {
            client,
            blueprint: None,
        }
    }

    #[must_use]
    pub fn with_blueprint(self, blueprint: Option<&'static dyn parlor::Model>) -> Self {
        Self { blueprint, ..self }
    }

    fn client(&self) -> &Arc<Client> {
        &self.client
    }

    fn blueprint(&self) -> Option<&'static dyn parlor::Model> {
        self.blueprint
    }

    pub async fn policy(&self, recall: Witness) -> Result<Option<ApiStrategy>, StrategyError> {
        let recall = recall.validate()?;
        Ok(nlhe::Lookup::lookup(self.client(), &recall)
            .await
            .map(|s| StrategyAPI::api_strategy_from(&s, &recall)))
    }

    /// Blueprint policy over every private holding at the live decision.
    /// This is intentionally an in-memory projection: it shares the hydrated
    /// encoder/profile behind range posteriors and avoids 1,326 round trips.
    pub fn strategies(&self, recall: Witness) -> Result<ApiStrategyRange, StrategyError> {
        let recall = recall.validate_observation()?;
        let blueprint = self.blueprint().ok_or(StrategyError::Range)?;
        Ok(ApiStrategyRange {
            entries: blueprint
                .strategies(&recall)
                .into_iter()
                .map(|combo| ApiStrategyRangeEntry {
                    obs: combo.observation(),
                    policy: combo.into_policy(),
                })
                .collect(),
        })
    }

    /// Runs a subgame solve of the recall's current decision, on a blocking thread, and returns
    /// the refined policy as an [`ApiSolved`] envelope. Expensive (seconds-scale); memoized via
    /// `cache_or`.
    pub async fn solve(&self, recall: Witness) -> Result<ApiSolved, StrategyError> {
        let recall = recall.validate()?;
        let blueprint = self.blueprint().ok_or(StrategyError::Solve)?;
        StrategyAPI::cache_or(recall.clone(), || async move {
            tokio::task::spawn_blocking(move || StrategyAPI::run_solve(blueprint, &recall))
                .await
                .expect("solve task panicked")
        })
        .await
    }

    /// Opponent's hole-card-level posterior range from hero's POV.
    pub fn range(&self, recall: Witness) -> Result<ApiOpponentRange, StrategyError> {
        self.posterior(recall, nlhe::NlheTurn::opponent)
    }

    /// Hero's hole-card-level **signalled** range — the posterior an
    /// opponent could form over hero's hand from hero's observed action
    /// history. Same response shape as [`Self::range`]; only the subject
    /// seat differs.
    pub fn signalled(&self, recall: Witness) -> Result<ApiOpponentRange, StrategyError> {
        self.posterior(recall, nlhe::NlheTurn::narrator)
    }

    /// Common shape for `/strategy/range` and `/strategy/signalled`: validate the witness,
    /// require an in-memory blueprint, and project the subject's `(observation, probability)`
    fn posterior<F>(&self, recall: Witness, subject: F) -> Result<ApiOpponentRange, StrategyError>
    where
        F: Fn(&Witness) -> nlhe::NlheTurn,
    {
        let recall = recall.validate_observation()?;
        let blueprint = self.blueprint().ok_or(StrategyError::Posterior)?;
        let subject = subject(&recall);
        Ok(ApiOpponentRange {
            decisions: blueprint.decisions(&recall, subject),
            entries: blueprint
                .observations(&recall, subject)
                .into_iter()
                .map(|Scored(obs, weight)| ApiRangeEntry { obs, weight })
                .collect(),
        })
    }

    /// Aggregate per-(street, edge) strategy frequency across the entire blueprint. Expensive —
    /// full table scan with a window function. Use sparingly; intended for diagnostics, not
    /// real-time UI. `weighted_freq` weighs a decision by its visits, and `avg_freq` counts every
    /// decision alike.
    pub async fn grid_usage(&self) -> Result<Vec<ApiGridUsage>, StrategyError> {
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
        let rows = self.client().query(sql, &[]).await.map_err(StrategyError::Grid)?;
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
    fn cache() -> &'static Mutex<HashMap<Witness, ApiSolved>> {
        static CACHE: OnceLock<Mutex<HashMap<Witness, ApiSolved>>> = OnceLock::new();
        CACHE.get_or_init(|| Mutex::new(HashMap::new()))
    }

    /// Memoization wrapper for expensive solves. With `CACHE_ENABLED=false`
    /// it's a no-op pass-through — every call re-runs `compute`.
    async fn cache_or<F, Fut>(key: Witness, compute: F) -> Result<ApiSolved, StrategyError>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<ApiSolved, StrategyError>>,
    {
        if !CACHE_ENABLED {
            return compute().await;
        }
        if let Some(hit) = StrategyAPI::cache().lock().unwrap().get(&key).cloned() {
            return Ok(hit);
        }
        compute().await.inspect(|solved| {
            StrategyAPI::cache().lock().unwrap().insert(key, solved.clone());
        })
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

    /// The solve itself, seeded afresh so that asking again is another sample.
    fn run_solve(blueprint: &'static dyn parlor::Model, recall: &Witness) -> Result<ApiSolved, StrategyError> {
        let solved = blueprint
            .solve(
                &Diary::default(),
                recall,
                Seed::from(rand::random::<u64>()),
                Duration::from_millis(DEFAULT_SOLVE_DEADLINE_MS),
            )
            .ok_or(StrategyError::Unvisited)?;
        let subgame = recall.subgame();
        let policy = ApiStrategy {
            history: subgame,
            present: blueprint.abstraction(&recall.seen()),
            choices: recall.head().choices(subgame.aggression()),
            field: recall.head().field(),
            spr: recall.head().geometry().tag(),
            accumulated: solved.policy().clone(),
            visits: solved.policy().keys().map(|edge| (*edge, solved.visits())).collect(),
            payoff: 0.0,
        };
        Ok(ApiSolved {
            kind: Kind::Solve,
            policy,
            iterations: solved.iterations() as u32,
            elapsed_ms: solved.elapsed().as_millis() as u32,
        })
    }
}
