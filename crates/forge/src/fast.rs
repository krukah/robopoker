//! Fast in-memory training session
use crate::*;
use daybook::*;
use mccfr::*;
use nlhe::Flagship;
use nlhe::NlheBlueprint;
use nlhe::Rows;
use std::sync::Arc;
use std::sync::Mutex;
use std::time::Instant;
use tokio_postgres::Client;
use tokio_postgres::binary_copy::BinaryCopyInWriter;

/// Fast in-memory training using Pluribus.
pub struct FastSession {
    client: Arc<Client>,
    solver: Flagship,
    flushed: Mutex<Instant>,
    exploit: Mutex<pokerkit::Utility>,
    started: Instant,
}

impl FastSession {
    pub async fn new(client: Arc<Client>) -> Self {
        Box::pin(PreTraining::run(&client)).await;
        crate::Tables::ensure_all(&client).await;
        Fingerprint::check(&client).await;
        Self {
            solver: NlheBlueprint::solver(client.clone()).await,
            client,
            flushed: Mutex::new(Instant::now()),
            exploit: Mutex::new(0.),
            started: Instant::now(),
        }
    }

    async fn snapshot(&self) {
        let profile = self.solver().profile();
        let epochs = profile.t();
        let infos = i64::try_from(profile.encounters_ref().len()).expect("info count fits in i64");
        let nodes = i64::try_from(
            profile
                .encounters_ref()
                .values()
                .map(std::collections::HashMap::len)
                .sum::<usize>(),
        )
        .expect("node count fits in i64");
        let exploit = *self.exploit().lock().expect("poison");
        let elapsed = i64::try_from(self.started().elapsed().as_secs()).expect("elapsed seconds fit in i64");
        let stamped = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("time")
            .as_secs();
        let stamped = i64::try_from(stamped).expect("unix seconds fit in i64");
        self.client().stage().await;
        let copy = format!(
            "COPY {t} (past, present, choices, context, edge, weight, regret, payoff, visits) FROM STDIN BINARY",
            t = daybook::staging()
        );
        let writer =
            BinaryCopyInWriter::new(self.client().copy_in(&copy).await.expect("copy_in"), NlheBlueprint::columns());
        futures::pin_mut!(writer);
        for row in self.solver().profile().rows() {
            row.write(writer.as_mut()).await;
        }
        writer.finish().await.expect("finish stream");
        self.client().merge().await;
        self.client().stamp(epochs).await;
        self.client()
            .snapshot(i64::try_from(epochs).expect("epoch count fits in i64"), infos, nodes, exploit, elapsed, stamped)
            .await;
        tracing::debug!(epoch = epochs, "profile sync complete");
    }
}

impl FastSession {
    fn solver(&self) -> &Flagship {
        &self.solver
    }

    fn solver_mut(&mut self) -> &mut Flagship {
        &mut self.solver
    }

    fn flushed(&self) -> &Mutex<Instant> {
        &self.flushed
    }

    fn exploit(&self) -> &Mutex<pokerkit::Utility> {
        &self.exploit
    }

    fn started(&self) -> Instant {
        self.started
    }
}

#[async_trait::async_trait]
impl Trainer for FastSession {
    fn client(&self) -> &Arc<Client> {
        &self.client
    }

    fn session_type(&self) -> &'static str {
        "fast"
    }

    async fn step(&mut self) {
        self.solver_mut().step();
    }

    async fn epoch(&self) -> usize {
        self.solver().profile().t()
    }

    async fn checkpoint(&self) -> Option<mccfr::Checkpoint> {
        self.solver().profile().metrics().and_then(mccfr::Metrics::checkpoint)
    }

    async fn summary(&self) -> String {
        self.solver()
            .profile()
            .metrics()
            .map_or_else(|| "training stopped".to_string(), Progress::summary)
    }

    async fn flush(&mut self) {
        let due = {
            let flushed = self.flushed().lock().expect("poison");
            flushed.elapsed() >= TrainingHyperParams::get().flush_interval()
        };
        if !due {
            return;
        }
        *self.flushed().lock().expect("poison") = Instant::now();
        let e = self.solver().profile().sum_regret();
        *self.exploit().lock().expect("poison") = e;
        tracing::debug!(exploit = e, "exploitability");
        tracing::debug!("periodic flush starting...");
        let labels = [
            vitals::KeyValue::new("session_type", self.session_type()),
            vitals::KeyValue::new("regime", format!("{}", pokerkit::Regime::current())),
        ];
        let m = vitals::metrics::Handles::get();
        m.mccfr_sum_regret().record(f64::from(e), &labels);
        let t0 = Instant::now();
        self.snapshot().await;
        m.mccfr_flush_duration_ms()
            .record(t0.elapsed().as_secs_f64() * 1000.0, &labels);
    }

    async fn sync(self) {
        self.snapshot().await;
    }
}
