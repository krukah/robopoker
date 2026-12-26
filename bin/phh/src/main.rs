//! Evaluate the blueprint against published poker hand histories.
//!
//! `agree` measures similarity and needs only a backend URL. `duel` measures value, and prefers
//! the database because it makes far too many policy lookups to want a round trip in front of
//! each one — `--api` trades that for needing no credentials, by memoizing the lookups and
//! fanning out across spots.

mod cli;
mod cli_error;
mod consts;
mod minds;
mod mode;
use cli::*;
use cli_error::*;
use consts::*;
use mode::*;

mod agree;
mod calibrate;
mod conform;
mod duel;
mod mind;
mod remote;
mod render;

use clap::Parser;
use clap::Subcommand;
use std::io::Write;

#[tokio::main(flavor = "multi_thread")]
async fn main() -> Result<(), CliError> {
    let cli = Cli::parse();
    writeln!(std::io::stderr().lock(), "reading {} ...", cli.data().display())?;
    let records = phh::Parse::load_dir(cli.data())?;
    writeln!(std::io::stderr().lock(), "parsed {} hands\n", records.len())?;
    match cli.mode() {
        Mode::Conform => conform::Conform::run(&records),
        Mode::Calibrate { player } => calibrate::Calibrate::run(&records, player.as_deref()),
        Mode::Agree { player, others, api } => agree::Agree::run(&records, api, player.as_deref(), *others).await,
        Mode::Duel(args) => duel::Args::run(&records, args).await,
    }
}
