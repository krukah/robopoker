use deuce::*;
use kicker::*;
use tokio_postgres::Error as PgErr;

/// Every way a [`super::TopologyAPI`] query fails: one variant per lookup,
/// so a caller can tell which query broke and still reach the database cause.
#[derive(Debug, thiserror::Error)]
pub enum TopologyError {
    #[error("fetch abstraction: {0}")]
    Abstraction(#[source] PgErr),
    #[error("fetch metric: {0}")]
    Metric(#[source] PgErr),
    #[error("no gloss for {0} — run the mechinterp binary")]
    Gloss(Abstraction),
    #[error("fetch abstraction equity: {0}")]
    AbsEquity(#[source] PgErr),
    #[error("fetch observation equity: {0}")]
    ObsEquity(#[source] PgErr),
    #[error("abstractions must be from the same street")]
    AbsStreets,
    #[error("observations must be from the same street")]
    ObsStreets,
    #[error("observation and abstraction must be from the same street")]
    MixStreets,
    #[error("fetch distance: {0}")]
    Distance(#[source] PgErr),
    #[error("fetch abstraction population: {0}")]
    AbsPopulation(#[source] PgErr),
    #[error("fetch observation population: {0}")]
    ObsPopulation(#[source] PgErr),
    #[error("fetch abstraction histogram: {0}")]
    AbsHistogram(#[source] PgErr),
    #[error("fetch observation histogram: {0}")]
    ObsHistogram(#[source] PgErr),
    #[error("explore with respect to observation: {0}")]
    ObsExplore(#[source] PgErr),
    #[error("explore with respect to abstraction: {0}")]
    AbsExplore(#[source] PgErr),
    #[error("fetch nearby abstractions: {0}")]
    AbsNearby(#[source] PgErr),
    #[error("fetch nearby abstractions for observation: {0}")]
    ObsNearby(#[source] PgErr),
    #[error("fetch similar observations: {0}")]
    ObsSimilar(#[source] PgErr),
    #[error("fetch observations similar to abstraction: {0}")]
    AbsSimilar(#[source] PgErr),
    #[error("replace observation: {0}")]
    Replace(#[source] PgErr),
    #[error("fetch neighbor abstraction: {0}")]
    AbsNeighbor(#[source] PgErr),
    #[error("fetch neighbor observation: {0}")]
    ObsNeighbor(#[source] PgErr),
    #[error("fetch k-farthest neighbors: {0}")]
    Farthest(#[source] PgErr),
    #[error("fetch k-nearest neighbors: {0}")]
    Nearest(#[source] PgErr),
    #[error("fetch given neighbors: {0}")]
    Given(#[source] PgErr),
    #[error("fetch river observation distribution: {0}")]
    ObsRiver(#[source] PgErr),
    #[error("fetch observation distribution: {0}")]
    ObsDistribution(#[source] PgErr),
    #[error("observation not found in database")]
    Missing(Observation),
    #[error("fetch river abstraction distribution: {0}")]
    AbsRiver(#[source] PgErr),
    #[error("fetch abstraction distribution: {0}")]
    AbsDistribution(#[source] PgErr),
}
