//! Database read operations for NLHE-specific types.
//!
//! Requires the `database` feature.
use super::*;
use daybook::*;
use deuce::*;
use kicker::*;
use mccfr::units::Mass;
use mccfr::*;
use pokerkit::*;
use std::sync::Arc;
use std::sync::OnceLock;
use tokio_postgres::Client;

/// The read interface between NLHE domain types and PostgreSQL: every SELECT
/// lives here, so no SQL leaks into business logic.
#[async_trait::async_trait]
pub trait Source: Send + Sync {
    async fn memory<H>(&self, info: NlheInfo<H>) -> Table<NlheEdge>
    where
        H: Hindsight;
    async fn encode(&self, iso: Isomorphism) -> Abstraction;
    async fn equity(&self, abs: Abstraction) -> Probability;
    async fn strategy<H>(&self, info: NlheInfo<H>) -> Vec<(Edge, Mass)>
    where
        H: Hindsight;
    async fn population(&self, abs: Abstraction) -> usize;
}

#[rustfmt::skip]
#[async_trait::async_trait]
impl Source for Client {
    async fn encode(&self, iso: Isomorphism) -> Abstraction {
        static SQL: OnceLock<String> = OnceLock::<String>::new();
        let sql = SQL.get_or_init(|| format!(
            "SELECT abs FROM {} WHERE obs = $1",
            isomorphism()
        ));
        self.query_one(sql.as_str(), &[&iso])
            .await
            .expect("isomorphism lookup")
            .get::<_, Abstraction>(0)
    }

    async fn memory<H>(&self, info: NlheInfo<H>) -> Table<NlheEdge>
    where
        H: Hindsight,
    {
        static SQL: OnceLock<String> = OnceLock::<String>::new();
        let sql = SQL.get_or_init(|| format!(
            "SELECT edge, weight::float8, regret::float8, payoff, visits::int8 \
             FROM   {} \
             WHERE  past    = $1 \
             AND    present = $2 \
             AND    choices = $3 \
             AND    context = $4",
            blueprint()
        ));
        self
            .query(sql.as_str(), &[&Past::from(&info), &info.bucket(), &info.choices(), &info.field()])
            .await
            .expect("memory lookup")
            .into_iter()
            .map(|row| {
                Learned(
                    NlheEdge::from(row.get::<_, Edge>(0)),
                    Encounter::new(row.get(1), row.get(2), row.get(3), row.get::<_, i64>(4).cast_unsigned()),
                )
            })
            .collect()
    }

    async fn strategy<H>(&self, info: NlheInfo<H>) -> Vec<(Edge, Mass)>
    where
        H: Hindsight,
    {
        static SQL: OnceLock<String> = OnceLock::<String>::new();
        let sql = SQL.get_or_init(|| format!(
            "SELECT edge, weight::float8 \
             FROM   {} \
             WHERE  past    = $1 \
             AND    present = $2 \
             AND    choices = $3 \
             AND    context = $4",
            blueprint()
        ));
        self.query(sql.as_str(), &[&Past::from(&info), &info.bucket(), &info.choices(), &info.field()])
            .await
            .expect("strategy lookup")
            .into_iter()
            .map(|row| {
                let edge = row.get::<_, Edge>(0);
                let weight = row.get::<_, f64>(1);
                (edge, weight)
            })
            .collect()
    }

    async fn equity(&self, abs: Abstraction) -> Probability {
        static SQL: OnceLock<String> = OnceLock::<String>::new();
        let sql = SQL.get_or_init(|| format!(
            "SELECT equity FROM {} WHERE abs = $1",
            abstraction()
        ));
        self.query_one(sql.as_str(), &[&abs])
            .await
            .expect("equity lookup")
            .get::<_, f32>(0)
    }

    async fn population(&self, abs: Abstraction) -> usize {
        static SQL: OnceLock<String> = OnceLock::<String>::new();
        let sql = SQL.get_or_init(|| format!(
            "SELECT population FROM {} WHERE abs = $1",
            abstraction()
        ));
        self.query_one(sql.as_str(), &[&abs])
            .await
            .expect("population lookup")
            .get::<_, i32>(0) as usize
    }
}

#[async_trait::async_trait]
impl Source for Arc<Client> {
    async fn encode(&self, iso: Isomorphism) -> Abstraction {
        self.as_ref().encode(iso).await
    }

    async fn memory<H>(&self, info: NlheInfo<H>) -> Table<NlheEdge>
    where
        H: Hindsight,
    {
        self.as_ref().memory(info).await
    }

    async fn strategy<H>(&self, info: NlheInfo<H>) -> Vec<(Edge, Mass)>
    where
        H: Hindsight,
    {
        self.as_ref().strategy(info).await
    }

    async fn equity(&self, abs: Abstraction) -> Probability {
        self.as_ref().equity(abs).await
    }

    async fn population(&self, abs: Abstraction) -> usize {
        self.as_ref().population(abs).await
    }
}
