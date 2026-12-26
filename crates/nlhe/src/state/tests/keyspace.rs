use super::super::keyspace::*;
use std::io::Write;

// lint:allow(test-ignore) a census, run by hand with REGIME set
/// Prints the table in `crates/nlhe/README.md`. Slow; pick the regime with `REGIME`:
/// `REGIME=taper cargo test -p nlhe --release keyspace -- --ignored --nocapture`.
#[test]
#[ignore = "walks the whole tree; run on demand"]
fn keyspace() {
    pokerkit::Regime::init_regime(match std::env::var("REGIME").as_deref() {
        Ok("slumbot") => pokerkit::Regime::Slumbot,
        Ok("taper") => pokerkit::Regime::Taper,
        Ok("narrow") => pokerkit::Regime::Narrow,
        _ => pokerkit::Regime::Pluribus,
    });
    let rows = Keyspace::walk().rows();
    let mut out = std::io::stdout().lock();
    rows.iter().for_each(|(name, keys, bound)| {
        writeln!(out, "{} {name:<10} keys {keys:?} info sets {bound}", pokerkit::Regime::current()).expect("stdout");
    });
    assert!(rows.windows(2).all(|w| w[0].2 <= w[1].2), "each lookback refines the one before");
}
