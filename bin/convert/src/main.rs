//! Interactive CLI for Poker Analysis
//!
//! Provides an interactive command-line interface for:
//! - Type conversions (Path, Edge, Abstraction, Observation, Isomorphism)
//! - Database queries (equity, distance, population, similarity, etc.)

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let _telemetry = vitals::TelemetryGuard::init();
    pokerkit::Signals::kys();
    pokerkit::Signals::brb();
    Box::pin(portal::CLI::run()).await
}
