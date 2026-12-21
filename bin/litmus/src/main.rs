//! Thin CLI wrapper around `litmus::Litmus`.
//!
//! Parses CLI args, wires strategy/training APIs, runs the catalog,
//! writes a markdown report.

mod cli;
mod cli_error;
mod universe;
use cli::*;
use cli_error::*;
use universe::*;

use clap::Parser;
use daybook::Ensure;
use daybook::Scoreboard;
use std::io::Write;
use std::path::PathBuf;

#[tokio::main(flavor = "multi_thread")]
async fn main() -> Result<(), CliError> {
    let cli = Cli::parse();
    cli.universe().boot();

    let scenarios = litmus::Schema::load(cli.scenarios())?;
    let client = daybook::Pool::db().await;
    let backend = portal::litmus::Backend::new(
        portal::StrategyAPI::new(client.clone()),
        portal::TrainingAPI::new(client.clone()),
    );
    let litmus = litmus::Litmus::new(backend);

    let outcomes = litmus.run(&scenarios).await?;

    let mut err = std::io::stderr();
    let (mut pass, mut fail, mut skip, mut error) = (0, 0, 0, 0);
    for o in &outcomes {
        match o.status() {
            litmus::Status::Pass => pass += 1,
            litmus::Status::Fail => fail += 1,
            litmus::Status::Skip => skip += 1,
            litmus::Status::Error => error += 1,
        }
        if !matches!(o.status(), litmus::Status::Pass) {
            writeln!(err, "  [{}] {}: {}", o.status().label(), o.case().name(), o.detail())?;
        }
    }

    let api_label = format!("rbp-{} {}", pokerkit::Regime::current(), pokerkit::Version::current());
    let status = litmus.status().await.ok();
    let grid_usage = litmus.grid_usage().await.ok();
    let report = litmus::Render::render(&api_label, status.as_ref(), &scenarios, &outcomes, grid_usage.as_deref());

    if let Some(path) = cli.out() {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, &report)?;
        writeln!(err, "wrote {}", path.display())?;
    } else {
        write!(std::io::stdout().lock(), "{report}")?;
    }

    let stamped = i64::try_from(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("time")
            .as_secs(),
    )
    .expect("seconds since the epoch fit in i64");
    let epoch = status.as_ref().map_or(0, kicker::ApiStatus::epoch);
    client.ensure::<daybook::Litmus>().await;
    client
        .record_litmus(epoch, i64::from(pass), i64::from(fail), i64::from(skip), i64::from(error), stamped)
        .await;

    writeln!(err, "summary: {pass} pass, {fail} fail, {skip} skip, {error} error")?;
    if fail + error > 0 {
        std::process::exit(1);
    }
    Ok(())
}
