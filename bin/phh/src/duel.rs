//! Tier 3 report: what the logged decisions were worth against our blueprint.
//!
//! Unlike `agree`, this reads the blueprint out of the database and into memory rather than
//! asking a backend over HTTP: a duel makes on the order of a million policy lookups, and none
//! of them can afford a round trip.
//!
//! Read `delta` against `t`.

use crate::cli_error::CliError;
use crate::minds::Minds;
use crate::render::Table;
use phh::Ledger;
use phh::Record;
use pokerkit::Config;
use pokerkit::Variant;
use std::io::Write;

/// Runouts sampled per decision when the log left the board short.
///
/// The corpus deals every hole card face-up and records however much of the
/// board was run out, so this covers only the streets a hand never reached — and
/// both branches of a duel walk the same worlds, so most of the sampling noise
/// differences out before it reaches the mean.
const WORLDS: usize = 32;

/// Fixed by default so two runs of the same blueprint produce the same number.
const SEED: u64 = 0x9E37_79B9_7F4A_7C15;

#[derive(clap::Args, Debug)]
pub struct Args {
    /// Cell of the bot zoo to score: `base`, `depth`, `world`, `dirac`, or a
    /// `+`-joined combination in that order.
    #[arg(long, default_value = "base")]
    pub variant: String,

    /// Restrict to one player's decisions, e.g. `Pluribus`.
    #[arg(long)]
    pub player: Option<String>,

    /// Invert `--player`: score everyone else instead. The control.
    #[arg(long)]
    pub others: bool,

    /// Runouts per decision where the log left the board short.
    #[arg(long, default_value_t = WORLDS)]
    pub worlds: usize,

    /// Seed for the runout sampling and the rollout's own choices.
    #[arg(long, default_value_t = SEED)]
    pub seed: u64,

    /// Consult the subgame solver at every rollout decision instead of the
    /// blueprint. Seconds per lookup — pair it with a small `--limit`.
    #[arg(long)]
    pub solve: bool,

    /// Score only the first N decisions.
    #[arg(long)]
    pub limit: Option<usize>,

    /// Score a running backend over HTTP instead of hydrating from `$DB_URL`.
    /// Slower per lookup but needs no credentials — see [`crate::remote`]. The
    /// deployment serves whichever blueprint it was started with, so `--variant`
    /// here selects the *solver* route rather than a local brain, and `--solve`
    /// is implied by any variant that has one.
    #[arg(long)]
    pub api: Option<String>,
}

impl Args {
    fn variant(&self) -> &str {
        &self.variant
    }

    fn player(&self) -> Option<&str> {
        self.player.as_deref()
    }

    fn others(&self) -> bool {
        self.others
    }

    fn worlds(&self) -> usize {
        self.worlds
    }

    fn seed(&self) -> u64 {
        self.seed
    }

    fn solve(&self) -> bool {
        self.solve
    }

    fn limit(&self) -> Option<usize> {
        self.limit
    }

    fn api(&self) -> Option<&str> {
        self.api.as_deref()
    }

    pub async fn run(records: &[Record], args: &Args) -> Result<(), CliError> {
        let spots = phh::Spot::harvest(records, args.player(), args.others());
        let spots = &spots[..args.limit().unwrap_or(spots.len()).min(spots.len())];
        writeln!(std::io::stderr(), "rolling out {} spots × {} worlds ...", Table::commas(spots.len()), args.worlds())?;
        let ledger = match args.api() {
            Some(api) => Args::remote(api, spots, args)?,
            None => Args::local(spots, args).await?,
        };
        Args::report(&ledger, args, spots.len())?;
        Ok(())
    }

    /// The in-memory path: hydrate the blueprint once, then roll out serially. Every
    /// lookup is a map read, so there is nothing for concurrency to hide.
    async fn local(spots: &[phh::Spot], args: &Args) -> Result<Ledger, CliError> {
        let variant = Variant::parse(args.variant()).ok_or_else(|| CliError::Variant(args.variant().to_string()))?;
        writeln!(std::io::stderr(), "hydrating the blueprint ...")?;
        let model = parlor::Players::hydrate_blueprint(daybook::Pool::db().await).await;
        let oracle = Minds::mind(variant, model, args.solve()).ok_or(CliError::Fish)?;
        Ok(spots
            .iter()
            .filter_map(|spot| {
                phh::Duel::play(&oracle, spot, &phh::Duel::worlds(spot, args.worlds(), args.seed()), args.seed())
            })
            .collect())
    }

    /// The over-the-wire path: memoize and fan out across spots, because the wall
    /// clock is round trips.
    ///
    /// `--variant` picks the route. `base` is a blueprint lookup; every other cell
    /// runs a CFR re-solve on the backend at roughly a second apiece, so pair those
    /// with a small `--limit` unless you mean to occupy the deployment for hours.
    fn remote(api: &str, spots: &[phh::Spot], args: &Args) -> Result<Ledger, CliError> {
        let variant = Variant::parse(args.variant()).ok_or_else(|| CliError::Variant(args.variant().to_string()))?;
        if variant.config().is_some_and(|Config { dirac, .. }| dirac) {
            writeln!(
                std::io::stderr(),
                "note: /strategy has no dirac route — scoring `{}` without it",
                variant.label()
            )?;
        }
        let route = crate::remote::Remote::endpoint(variant).ok_or(CliError::Fish)?;
        let oracle = crate::remote::Remote::new(api, route);
        writeln!(
            std::io::stderr(),
            "route /strategy/{route}{}",
            if oracle.solves() { " — a CFR re-solve per lookup" } else { "" }
        )?;
        let ledger = crate::remote::Remote::ledger(&oracle, spots, args.worlds(), args.seed());
        writeln!(std::io::stderr(), "{} distinct information sets queried", Table::commas(oracle.hits()))?;
        Ok(ledger)
    }

    fn report(all: &Ledger, args: &Args, attempted: usize) -> std::io::Result<()> {
        let mut out = std::io::stdout().lock();
        let who = match (args.player(), args.others()) {
            (Some(name), false) => name.to_string(),
            (Some(name), true) => format!("everyone but {name}"),
            (None, _) => "every player".to_string(),
        };
        writeln!(
            out,
            "## Decision value — {who} vs `{}` ({} of {} spots scored, {} rollouts)\n",
            args.variant(),
            Table::commas(all.n()),
            Table::commas(attempted),
            Table::commas(all.worlds()),
        )?;
        let mut table = Table::new(&["street", "n", "delta", "per 100", "stderr", "t"], &[8, 8, 10, 10, 10, 8]);
        let row = |label: &str, l: &Ledger| {
            vec![
                label.to_string(),
                Table::commas(l.n()),
                format!("{:+.4}", l.delta()),
                format!("{:+.2}", l.per_hundred()),
                format!("{:.4}", l.stderr()),
                format!("{:+.2}", l.t()),
            ]
        };
        for street in [deuce::Street::Flop, deuce::Street::Turn, deuce::Street::Rive] {
            table.push(row(&format!("{street:?}"), &all.on(street)));
        }
        table.push(row("all", all));
        write!(out, "{table}")?;
        writeln!(out, "\n### What each logged action was worth\n")?;
        let mut table = Table::new(&["they played", "n", "share", "delta"], &[12, 8, 8, 10]);
        for (edge, n, delta) in all.by_edge() {
            table.push(vec![
                format!("{edge}"),
                Table::commas(n),
                Table::pct(n, all.n()),
                format!("{delta:+.4}"),
            ]);
        }
        write!(out, "{table}")?;
        writeln!(
            out,
            "\n`delta` is big blinds the logged decision gained over ours, playing both out with our\n\
             own strategy on both seats in the same cards. Positive means they out-decided us. The\n\
             comparison leans our way — their action was chosen against human professionals, not\n\
             against us, and our bot plays the continuation — so a positive `delta` is real evidence\n\
             and a negative one is not. `t` is `delta` in standard errors; inside ±2 the sign is\n\
             noise. Blueprint had nothing to say at {} rollout decisions.",
            Table::commas(all.misses()),
        )?;
        Ok(())
    }
}
