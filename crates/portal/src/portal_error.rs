use crate::BlueprintUse;
use crate::PortalQuery;
use kicker::Abstraction;
use pokerkit::Variant;

/// Everything the analysis APIs and the casino can fail on.
#[derive(Debug, thiserror::Error)]
pub enum PortalError {
    #[error("{query}: {source}")]
    Query {
        query: PortalQuery,
        source: tokio_postgres::Error,
    },
    #[error(transparent)]
    Postgres(#[from] tokio_postgres::Error),
    #[error(transparent)]
    Count(#[from] std::num::TryFromIntError),
    #[error("abstractions must be from the same street")]
    AbstractionStreets,
    #[error("observations must be from the same street")]
    ObservationStreets,
    #[error("observation and abstraction must be from the same street")]
    MixedStreets,
    #[error("no gloss for {0} — run the mechinterp binary")]
    NoGloss(Abstraction),
    #[error("observation not found in database")]
    MissingObservation,
    #[error("{0} requires in-memory blueprint")]
    NoBlueprint(BlueprintUse),
    #[error("variant {} needs a blueprint but this Casino was started without one", .0.label())]
    BlueprintVariant(Variant),
    #[error("room not found")]
    RoomNotFound,
    #[error(transparent)]
    Socket(#[from] actix_ws::Closed),
    #[error(transparent)]
    Rule(#[from] kicker::RuleError),
    #[error(transparent)]
    Arena(#[from] arena::ArenaError),
}

impl PortalError {
    /// Labels a failed query with what it was fetching.
    pub fn query(query: PortalQuery) -> impl FnOnce(tokio_postgres::Error) -> Self {
        move |source| Self::Query { query, source }
    }
}
