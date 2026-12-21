//! Training mode selection from command line arguments.
use crate::*;
use daybook::Check;
use daybook::Schema;
use nlhe::NlheBlueprint;

/// Training mode parsed from command line arguments
pub enum Mode {
    Status,
    Cluster,
    Recluster,
    Fast,
    Slow,
    Reset,
    Forget,
    Deep(std::path::PathBuf),
}

impl Mode {
    pub async fn run(self) {
        match self {
            Self::Deep(dir) => DeepSession::new(dir).train(),
            Self::Fast => {
                Box::pin(FastSession::new(daybook::Pool::db().await))
                    .await
                    .train()
                    .await;
            }
            Self::Slow => {
                Box::pin(SlowSession::new(daybook::Pool::db().await))
                    .await
                    .train()
                    .await;
            }
            Self::Reset => Self::reset(&*daybook::Pool::db().await).await,
            Self::Forget => Self::forget(&*daybook::Pool::db().await).await,
            Self::Status => daybook::Pool::db().await.status().await,
            Self::Cluster => Box::pin(PreTraining::run(&daybook::Pool::db().await)).await,
            Self::Recluster => PreTraining::clear(&*daybook::Pool::db().await).await,
        }
    }

    async fn reset(client: &tokio_postgres::Client) {
        // Drop the blueprint table first so `ensure_all` recreates it with the canonical schema
        // (UNIQUE constraint included).
        tracing::debug!("Dropping blueprint table before ensure...");
        client
            .execute(&format!("DROP TABLE IF EXISTS {}", daybook::blueprint()), &[])
            .await
            .expect("drop blueprint");
        crate::Tables::ensure_all(client).await;
        tracing::debug!("Truncating blueprint table...");
        client
            .execute(<NlheBlueprint as Schema>::truncates(), &[])
            .await
            .expect("truncate blueprint");
        tracing::debug!("Resetting epoch counter...");
        client
            .execute(<EpochMeta as Schema>::truncates(), &[])
            .await
            .expect("reset epoch");
        tracing::debug!("Truncating snapshot table...");
        client
            .batch_execute(<Snapshot as Schema>::truncates())
            .await
            .expect("truncate snapshot");
        tracing::debug!("Truncating regime fingerprint...");
        client
            .batch_execute(<crate::Fingerprint as Schema>::truncates())
            .await
            .expect("truncate fingerprint");
        // lint:allow(happy-path-log) completion line of an operator-run CLI command
        tracing::info!("Reset complete.");
    }

    async fn forget(client: &tokio_postgres::Client) {
        tracing::debug!("Truncating hand history tables...");
        // The backend creates these on first serve, so a fresh database has none to truncate.
        client
            .batch_execute(&format!(
                "DO $$ DECLARE t text; BEGIN \
                 FOREACH t IN ARRAY ARRAY['{}', '{}', '{}', '{}'] LOOP \
                 IF to_regclass(t) IS NOT NULL THEN EXECUTE format('TRUNCATE TABLE %I CASCADE', t); END IF; \
                 END LOOP; END $$;",
                daybook::actions(),
                daybook::players(),
                daybook::hands(),
                daybook::rooms(),
            ))
            .await
            .expect("truncate hand histories");
        // lint:allow(happy-path-log) completion line of an operator-run CLI command
        tracing::info!("Forget complete.");
    }
}
