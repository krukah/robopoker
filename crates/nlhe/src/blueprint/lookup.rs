//! Blueprint policy lookup via database queries — resolving a recall into a
//! trained strategy, shared by the analysis API and the CPU players.
use super::*;
use deuce::Isomorphism;
use kicker::*;
use mccfr::*;
use pokerkit::Probability;
use std::sync::OnceLock;

/// Namespace for the lookup routines.
pub struct Lookup;

impl Lookup {
    fn abs_sql() -> &'static str {
        static SQL: OnceLock<&str> = OnceLock::<&str>::new();
        SQL.get_or_init(|| daybook::Pool::leaked(format!("SELECT abs FROM {} WHERE obs = $1", daybook::isomorphism())))
    }

    fn policy_sql() -> &'static str {
        static SQL: OnceLock<&str> = OnceLock::<&str>::new();
        SQL.get_or_init(|| {
            daybook::Pool::leaked(format!(
                "SELECT edge, weight::float8 AS weight, visits::int8 AS visits, payoff FROM {} \
             WHERE past = $1 AND present = $2 AND choices = $3 AND context = $4",
                daybook::blueprint()
            ))
        })
    }

    /// Trained blueprint strategy for a recall state: one query to map the
    /// observation to its abstraction bucket, one to fetch that info set's
    /// accumulated weights. `None` if either is missing.
    pub async fn lookup(client: &tokio_postgres::Client, recall: &Witness) -> Option<Strategy> {
        let iso = Isomorphism::from(recall.seen());
        let abs = client
            .query_one(Lookup::abs_sql(), &[&iso])
            .await
            .map(|row| row.get::<_, Abstraction>(0))
            .inspect_err(|e| tracing::warn!("obs_to_abs failed: {e}"))
            .ok()?;
        let info = NlheInfo::<Myopic>::from((recall, abs));
        let sql = Lookup::policy_sql();
        let rows = client
            .query(sql, &[&Past::recalled(recall), &info.bucket(), &info.choices(), &info.field()])
            .await
            .inspect_err(|e| tracing::warn!("blueprint query failed: {e}"))
            .ok()?;
        match rows.len() {
            0 => {
                tracing::debug!(
                    "blueprint miss: past={} present={} choices={}",
                    info.subgame(),
                    info.bucket(),
                    info.choices()
                );
                None
            }
            _ => Some(Strategy::from((
                info,
                rows.into_iter()
                    .map(|row| {
                        Decision::new(
                            NlheEdge::from(row.get::<_, Edge>("edge")),
                            row.get::<_, f64>("weight") as Probability,
                            row.get::<_, i64>("visits").cast_unsigned(),
                            row.get::<_, f32>("payoff"),
                        )
                    })
                    .collect::<Vec<_>>(),
            ))),
        }
    }
}
