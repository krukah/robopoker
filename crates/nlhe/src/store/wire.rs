//! Blueprint row on the binary COPY wire.
//!
//! Requires the `server` feature.
use super::*;
use kicker::*;
use mccfr::units::Accrual;
use mccfr::units::Mass;
use pokerkit::*;
use std::pin::Pin;
use tokio_postgres::binary_copy::BinaryCopyInWriter;

/// One blueprint row in domain types, column order `(past, present, choices, context, edge,
/// weight, regret, payoff, visits)`. Every field is passed to postgres as its domain type — the
/// SQL codecs live on the types themselves (`Path`/`Field`/`Edge` under kicker's `sql` feature,
/// [`NlheSecret`] and [`Past`] here) — so no hand-rolled primitive conversions leak into the
/// profile or sinks.
pub struct Wire {
    past: Past,
    present: NlheSecret,
    choices: Path,
    context: Field,
    edge: Edge,
    weight: Mass,
    regret: Accrual,
    payoff: Utility,
    visits: u64,
}

impl<H> From<(&NlheInfo<H>, &NlheEdge, &mccfr::Encounter)> for Wire
where
    H: Hindsight,
{
    fn from((info, edge, encounter): (&NlheInfo<H>, &NlheEdge, &mccfr::Encounter)) -> Self {
        Self {
            past: Past::from(info),
            present: info.bucket(),
            choices: info.choices(),
            context: info.field(),
            edge: Edge::from(*edge),
            weight: encounter.weight(),
            regret: encounter.regret(),
            payoff: encounter.payoff(),
            visits: encounter.visits(),
        }
    }
}

impl Wire {
    pub fn past(&self) -> Past {
        self.past
    }

    pub fn present(&self) -> NlheSecret {
        self.present
    }

    pub fn choices(&self) -> Path {
        self.choices
    }

    pub fn context(&self) -> Field {
        self.context
    }

    pub fn edge(&self) -> Edge {
        self.edge
    }

    pub fn weight(&self) -> Mass {
        self.weight
    }

    pub fn regret(&self) -> Accrual {
        self.regret
    }

    pub fn payoff(&self) -> Utility {
        self.payoff
    }

    pub fn visits(&self) -> u64 {
        self.visits
    }
}

#[rustfmt::skip]
#[async_trait::async_trait]
impl daybook::Row for Wire {
    async fn write(self, writer: Pin<&mut BinaryCopyInWriter>) {
        writer
            .write(&[
                &self.past(),
                &self.present(),
                &self.choices(),
                &self.context(),
                &self.edge(),
                &self.weight(),
                &self.regret(),
                &self.payoff(),
                &(self.visits().cast_signed()),
            ])
            .await
            .expect("write");
    }
}
