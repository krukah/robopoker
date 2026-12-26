//! Slow distributed training session
use crate::workers::*;
use crate::*;
use std::sync::Arc;
use tokio_postgres::Client;

/// Slow distributed training using Worker pool.
///
/// Uses Pluribus configuration via [`Pool`].
pub struct SlowSession {
    client: Arc<Client>,
    pool: Pool,
}

impl SlowSession {
    pub async fn new(client: Arc<Client>) -> Self {
        assert_eq!(pokerkit::Lookback::current(), pokerkit::Lookback::Street, "--slow trains only --lookback street");
        Box::pin(PreTraining::run(&client)).await;
        crate::Tables::ensure_all(&client).await;
        Fingerprint::check(&client).await;
        Self {
            pool: Pool::new(&client),
            client,
        }
    }
}

impl SlowSession {
    fn pool(&self) -> &Pool {
        &self.pool
    }
}

#[async_trait::async_trait]
impl Trainer for SlowSession {
    fn client(&self) -> &Arc<Client> {
        &self.client
    }

    fn session_type(&self) -> &'static str {
        "slow"
    }

    async fn step(&mut self) {
        self.pool().step().await;
    }

    async fn epoch(&self) -> usize {
        self.pool().epoch()
    }

    async fn checkpoint(&self) -> Option<mccfr::Checkpoint> {
        self.pool().checkpoint()
    }

    async fn summary(&self) -> String {
        self.pool().summary()
    }

    async fn sync(self) {
        // SlowSession writes directly to DB, no sync needed
    }
}
