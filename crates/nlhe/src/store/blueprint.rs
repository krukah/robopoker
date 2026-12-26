#[cfg(feature = "server")]
use super::*;
#[cfg(feature = "server")]
use mccfr::*;
#[cfg(feature = "server")]
use std::sync::OnceLock;

/// The blueprint table: one row per info-edge pair of an [`Book<NlheInfo>`].
#[cfg(feature = "server")]
pub struct NlheBlueprint;

#[cfg(feature = "server")]
impl daybook::Schema for NlheBlueprint {
    fn name() -> &'static str {
        daybook::blueprint()
    }

    fn columns() -> &'static [tokio_postgres::types::Type] {
        static COLS: OnceLock<Vec<tokio_postgres::types::Type>> = OnceLock::<Vec<tokio_postgres::types::Type>>::new();
        COLS.get_or_init(|| {
            vec![
                tokio_postgres::types::Type::BYTEA,  // past (the key's hindsight words)
                tokio_postgres::types::Type::INT2,   // present (abstraction bucket)
                tokio_postgres::types::Type::INT8,   // choices (available edges)
                tokio_postgres::types::Type::INT4,   // context (button-anchored field)
                tokio_postgres::types::Type::INT8,   // edge (action taken)
                tokio_postgres::types::Type::FLOAT8, // weight
                tokio_postgres::types::Type::FLOAT8, // regret
                tokio_postgres::types::Type::FLOAT4, // payoff
                tokio_postgres::types::Type::INT8,   // visits
            ]
        })
    }

    fn copy() -> &'static str {
        static SQL: OnceLock<&str> = OnceLock::<&str>::new();
        SQL.get_or_init(|| {
            daybook::Pool::leaked(format!(
                "COPY {} (past, present, choices, context, edge, weight, regret, payoff, visits) FROM STDIN BINARY",
                daybook::blueprint()
            ))
        })
    }

    fn creates() -> &'static str {
        static SQL: OnceLock<&str> = OnceLock::<&str>::new();
        SQL.get_or_init(|| {
            daybook::Pool::leaked(format!(
                "CREATE TABLE IF NOT EXISTS {} (
                edge       BIGINT,
                past       BYTEA,
                present    SMALLINT,
                choices    BIGINT,
                context    INT,
                weight     DOUBLE PRECISION,
                regret     DOUBLE PRECISION,
                payoff     REAL,
                visits     BIGINT DEFAULT 0,
                UNIQUE     (past, present, choices, context, edge)
            ) WITH (fillfactor = 50);",
                daybook::blueprint(),
            ))
        })
    }

    /// None beyond the `UNIQUE` key: every flush rewrites every row, and half-empty pages
    /// (`fillfactor = 50`) keep those rewrites in place, off any index.
    fn indices() -> &'static str {
        ""
    }

    fn truncates() -> &'static str {
        static SQL: OnceLock<&str> = OnceLock::<&str>::new();
        SQL.get_or_init(|| daybook::Pool::leaked(format!("TRUNCATE TABLE {};", daybook::blueprint())))
    }

    fn freeze() -> &'static str {
        static SQL: OnceLock<&str> = OnceLock::<&str>::new();
        let t = daybook::blueprint();
        SQL.get_or_init(|| {
            daybook::Pool::leaked(format!(
                "ALTER TABLE {t} SET (fillfactor = 100);
             ALTER TABLE {t} SET (autovacuum_enabled = false);"
            ))
        })
    }
}

#[cfg(feature = "server")]
impl NlheBlueprint {
    /// Widen a table created with `weight REAL, regret REAL, visits INT` to the f64 / f64 / i64
    /// the trainer now writes over binary COPY, in one rewrite. A no-op once wide. Only writers
    /// run it: the rewrite takes an exclusive lock, and readers cast (`::float8`, `::int8`), so
    /// they read either width.
    pub fn widen() -> &'static str {
        static SQL: OnceLock<&str> = OnceLock::<&str>::new();
        SQL.get_or_init(|| {
            daybook::Pool::leaked(format!(
                "DO $$ BEGIN
                IF EXISTS (SELECT 1 FROM pg_attribute WHERE attrelid = '{t}'::regclass AND (
                       (attname = 'weight' AND atttypid = 'real'::regtype)
                    OR (attname = 'regret' AND atttypid = 'real'::regtype)
                    OR (attname = 'visits' AND atttypid = 'integer'::regtype))) THEN
                    ALTER TABLE {t}
                        ALTER COLUMN weight TYPE DOUBLE PRECISION,
                        ALTER COLUMN regret TYPE DOUBLE PRECISION,
                        ALTER COLUMN visits TYPE BIGINT;
                END IF;
            END $$;",
                t = daybook::blueprint(),
            ))
        })
    }

    /// The blueprint profile, read back from the table at its current epoch.
    pub async fn profile<H>(client: std::sync::Arc<tokio_postgres::Client>) -> Book<NlheInfo<H>>
    where
        H: kicker::Hindsight,
    {
        tracing::debug!("{:<32}{:<32}", "loading blueprint", "from database");
        let epoch_sql = format!("SELECT value FROM {} WHERE key = 'current'", daybook::epoch());
        let epochs = client
            .query_opt(&epoch_sql, &[])
            .await
            .ok()
            .flatten()
            .map(|r| r.get::<_, i64>(0) as usize)
            .expect("to have already created epoch metadata");
        let blueprint_sql = format!(
            "SELECT past, present, choices, context, edge, weight::float8, regret::float8, payoff, visits::int8 FROM {}",
            daybook::blueprint()
        );
        let mut encounters = FxHashMap::default();
        for row in client
            .query(&blueprint_sql, &[])
            .await
            .expect("to have already created blueprint")
        {
            let past = row.get::<_, Past>(0);
            let present = row.get::<_, kicker::Abstraction>(1);
            let choices = row.get::<_, kicker::Path>(2);
            let field = row.get::<_, kicker::Field>(3);
            let edge = NlheEdge::from(row.get::<_, kicker::Edge>(4));
            let weight = row.get::<_, f64>(5);
            let regret = row.get::<_, f64>(6);
            let payoff = row.get::<_, f32>(7);
            let visits = row.get::<_, i64>(8).cast_unsigned();
            let bucket = NlheInfo::from((past.hindsight::<H>(), present, choices, field));
            encounters
                .entry(bucket)
                .or_insert_with(Table::default)
                .entry(&edge)
                .clone_from(&Encounter::new(weight, regret, payoff, visits));
        }
        tracing::debug!("{:<32}{:<32}", format!("{} infos", encounters.len()), "from database");
        tracing::debug!("{:<32}{:<32}", format!("{epochs} iters"), "from database");
        Book::new(epochs, encounters)
    }

    /// A solver over the stored blueprint and the stored abstraction.
    pub async fn solver<H, R, W, S>(
        client: std::sync::Arc<tokio_postgres::Client>,
    ) -> Tabular<NlheEncoder<H>, R, W, S, 128>
    where
        H: kicker::Hindsight,
        R: RegretSchedule,
        W: WeightSchedule,
        S: SamplingScheme,
    {
        Tabular::new(Self::profile(client.clone()).await, <NlheEncoder<H> as daybook::Hydrate>::hydrate(client).await)
    }
}
