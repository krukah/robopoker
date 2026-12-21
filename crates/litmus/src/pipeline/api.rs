//! `Litmus` — high-level facade over the litmus pipeline.
//!
//! Generic over an `Ops` impl so the same facade serves the CLI binary
//! (direct DB) and HTTP handlers (server-side wrap of `StrategyAPI`).

use crate::*;
use kicker::{ApiGridUsage, ApiStatus};

pub struct Litmus<O>
where
    O: Ops,
{
    ops: O,
}

impl<O> Litmus<O>
where
    O: Ops,
{
    pub fn new(ops: O) -> Self {
        Self { ops }
    }

    pub fn ops(&self) -> &O {
        &self.ops
    }

    /// Run the full catalog: expand families, evaluate every concrete case.
    pub async fn run(&self, scenarios: &Scenarios) -> Result<Vec<Outcome>, LitmusError> {
        let catalog = Catalog::new(scenarios);
        let cases = Compose::resolve(scenarios)?;
        let mut outcomes = Vec::with_capacity(cases.len());
        for case in &cases {
            outcomes.push(Evaluate::evaluate(self.ops(), &catalog, case).await);
        }
        Ok(outcomes)
    }

    /// Run the catalog and produce a markdown report.
    pub async fn report(&self, scenarios: &Scenarios, api_label: &str) -> Result<String, LitmusError> {
        let outcomes = self.run(scenarios).await?;
        let status = self.ops().status().await.ok();
        let grid_usage = self.ops().grid_usage().await.ok();
        Ok(Render::render(api_label, status.as_ref(), scenarios, &outcomes, grid_usage.as_deref()))
    }

    pub async fn status(&self) -> Result<ApiStatus, O::Error> {
        self.ops().status().await
    }

    pub async fn grid_usage(&self) -> Result<Vec<ApiGridUsage>, O::Error> {
        self.ops().grid_usage().await
    }
}
