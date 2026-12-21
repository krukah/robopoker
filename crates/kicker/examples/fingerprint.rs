//! Prints the game-tree fingerprint for each regime. Two trainers agreeing on
//! this can share a blueprint table; two that disagree must not.
//!
//! `cargo run -p kicker --example fingerprint`
use kicker::Pluribus;
use kicker::Regimen;
use kicker::Slumbot;
use std::io::Write;

fn main() -> std::io::Result<()> {
    let ref mut out = std::io::stdout().lock();
    for regimen in [&Pluribus as &dyn Regimen, &Slumbot] {
        writeln!(out, "{}\n{}\n", regimen.digest(), regimen.config())?;
    }
    Ok(())
}
