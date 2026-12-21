//! Interactive CLI for abstraction topology queries.
//!
//! Provides commands for type conversions and database queries.
use crate::*;
use clap::Parser;
use deuce::*;
use kicker::*;
use std::io::Write;

pub struct CLI(TopologyAPI);

impl From<TopologyAPI> for CLI {
    fn from(api: TopologyAPI) -> Self {
        Self(api)
    }
}

impl CLI {
    pub async fn run() -> std::io::Result<()> {
        tracing::debug!("entering topology");
        let cli = Self(TopologyAPI::from(daybook::Pool::db().await));
        loop {
            write!(std::io::stdout(), "> ")?;
            let ref mut input = String::new();
            std::io::stdout().flush()?;
            std::io::stdin().read_line(input)?;
            match input.trim() {
                "quit" | "exit" => return Ok(()),
                _ => {
                    if let Err(e) = Box::pin(cli.handle(input)).await {
                        writeln!(std::io::stderr(), "{e}")?;
                    }
                }
            }
        }
    }

    async fn handle(&self, input: &str) -> Result<(), Box<dyn std::error::Error>> {
        match Query::try_parse_from(std::iter::once("> ").chain(input.split_whitespace()))? {
            Query::Abstraction { target } => self.abstraction(target).await,
            Query::Distance { target1, target2 } => Box::pin(self.distance(target1, target2)).await,
            Query::Equity { target } => self.equity(target).await,
            Query::Population { target } => self.population(target).await,
            Query::Similar { target } => self.similar(target).await,
            Query::Nearby { target } => self.nearby(target).await,
            Query::Composition { target } => self.composition(target).await,
            Query::Path { value } => CLI::path(value),
            Query::Edge { value } => CLI::edge(value),
            Query::AbsFromInt { value } => CLI::abs_from_int(value),
            Query::ObsFromInt { value } => CLI::obs_from_int(value),
            Query::Isomorphism { value } => CLI::isomorphism(value),
            Query::Mechinterp { target } => self.mechinterp(target).await,
            Query::Scoreboard => self.scoreboard().await,
        }
    }

    async fn abstraction(&self, target: String) -> Result<(), Box<dyn std::error::Error>> {
        if let Ok(obs) = Observation::try_from(target.as_str()) {
            writeln!(std::io::stdout(), "{}", self.0.obs_to_abs(obs).await?)?;
            return Ok(());
        }
        Err("invalid abstraction target".into())
    }

    async fn distance(&self, target1: String, target2: String) -> Result<(), Box<dyn std::error::Error>> {
        if let (Ok(o1), Ok(o2)) = (Observation::try_from(target1.as_str()), Observation::try_from(target2.as_str())) {
            writeln!(std::io::stdout(), "{:.4}", Box::pin(self.0.obs_distance(o1, o2)).await?)?;
            return Ok(());
        }
        if let (Ok(a1), Ok(a2)) = (Abstraction::try_from(target1.as_str()), Abstraction::try_from(target2.as_str())) {
            writeln!(std::io::stdout(), "{:.4}", self.0.abs_distance(a1, a2).await?)?;
            return Ok(());
        }
        Err("invalid distance targets".into())
    }

    async fn equity(&self, target: String) -> Result<(), Box<dyn std::error::Error>> {
        if let Ok(obs) = Observation::try_from(target.as_str()) {
            writeln!(std::io::stdout(), "{:.4}", self.0.obs_equity(obs).await?)?;
            return Ok(());
        }
        if let Ok(abs) = Abstraction::try_from(target.as_str()) {
            writeln!(std::io::stdout(), "{:.4}", self.0.abs_equity(abs).await?)?;
            return Ok(());
        }
        Err("invalid equity target".into())
    }

    async fn population(&self, target: String) -> Result<(), Box<dyn std::error::Error>> {
        if let Ok(obs) = Observation::try_from(target.as_str()) {
            writeln!(std::io::stdout(), "{}", self.0.obs_population(obs).await?)?;
            return Ok(());
        }
        if let Ok(abs) = Abstraction::try_from(target.as_str()) {
            writeln!(std::io::stdout(), "{}", self.0.abs_population(abs).await?)?;
            return Ok(());
        }
        Err("invalid population target".into())
    }

    async fn similar(&self, target: String) -> Result<(), Box<dyn std::error::Error>> {
        if let Ok(obs) = Observation::try_from(target.as_str()) {
            let members = self
                .0
                .obs_similar(obs)
                .await?
                .iter()
                .map(|obs| (obs, Strength::from(Hand::from(*obs))))
                .map(|(o, s)| format!(" - {o:<18} {s}"))
                .collect::<Vec<String>>()
                .join("\n");
            writeln!(std::io::stdout(), "{members}")?;
            return Ok(());
        }
        if let Ok(abs) = Abstraction::try_from(target.as_str()) {
            let members = self
                .0
                .abs_similar(abs)
                .await?
                .iter()
                .map(|obs| (obs, Strength::from(Hand::from(*obs))))
                .map(|(o, s)| format!(" - {o:<18} {s}"))
                .collect::<Vec<String>>()
                .join("\n");
            writeln!(std::io::stdout(), "{members}")?;
            return Ok(());
        }
        Err("invalid similarity target".into())
    }

    async fn nearby(&self, target: String) -> Result<(), Box<dyn std::error::Error>> {
        if let Ok(obs) = Observation::try_from(target.as_str()) {
            let neighborhood = self
                .0
                .obs_nearby(obs)
                .await?
                .iter()
                .enumerate()
                .map(|(i, (abs, dist))| format!("{:>2}. {} ({:.4})", i + 1, abs, dist))
                .collect::<Vec<String>>()
                .join("\n");
            writeln!(std::io::stdout(), "{neighborhood}")?;
            return Ok(());
        }
        if let Ok(abs) = Abstraction::try_from(target.as_str()) {
            let neighborhood = self
                .0
                .abs_nearby(abs)
                .await?
                .iter()
                .enumerate()
                .map(|(i, (abs, dist))| format!("{:>2}. {} ({:.4})", i + 1, abs, dist))
                .collect::<Vec<String>>()
                .join("\n");
            writeln!(std::io::stdout(), "{neighborhood}")?;
            return Ok(());
        }
        Err("invalid neighborhood target".into())
    }

    async fn composition(&self, target: String) -> Result<(), Box<dyn std::error::Error>> {
        if let Ok(obs) = Observation::try_from(target.as_str()) {
            let distribution = self
                .0
                .obs_histogram(obs)
                .await?
                .distribution()
                .iter()
                .enumerate()
                .map(|(i, (abs, dist))| format!("{:>2}. {} ({:.4})", i + 1, abs, dist))
                .collect::<Vec<String>>()
                .join("\n");
            writeln!(std::io::stdout(), "{distribution}")?;
            return Ok(());
        }
        if let Ok(abs) = Abstraction::try_from(target.as_str()) {
            let distribution = self
                .0
                .abs_histogram(abs)
                .await?
                .distribution()
                .iter()
                .enumerate()
                .map(|(i, (abs, dist))| format!("{:>2}. {} ({:.4})", i + 1, abs, dist))
                .collect::<Vec<String>>()
                .join("\n");
            writeln!(std::io::stdout(), "{distribution}")?;
            return Ok(());
        }
        Err("invalid histogram target".into())
    }

    fn path(value: i64) -> Result<(), Box<dyn std::error::Error>> {
        let path = Path::<1>::from(value);
        writeln!(std::io::stdout(), "Path({value})")?;
        writeln!(std::io::stdout(), "  Display:  {path}")?;
        writeln!(std::io::stdout(), "  Length:   {}", path.length())?;
        writeln!(std::io::stdout(), "  Aggro:    {}", path.aggression())?;
        writeln!(std::io::stdout(), "  Edges:    {:?}", Vec::<Edge>::from(path))?;
        Ok(())
    }

    fn edge(value: u8) -> Result<(), Box<dyn std::error::Error>> {
        let edge = Edge::from(value);
        writeln!(std::io::stdout(), "Edge({value})")?;
        writeln!(std::io::stdout(), "  Display:  {edge}")?;
        writeln!(std::io::stdout(), "  Is choice: {}", edge.is_choice())?;
        writeln!(std::io::stdout(), "  Is aggro:  {}", edge.is_aggro())?;
        Ok(())
    }

    fn abs_from_int(value: i16) -> Result<(), Box<dyn std::error::Error>> {
        let abs = Abstraction::from(value);
        writeln!(std::io::stdout(), "Abstraction({value})")?;
        writeln!(std::io::stdout(), "  Display:  {abs}")?;
        writeln!(std::io::stdout(), "  Street:   {}", abs.street())?;
        writeln!(std::io::stdout(), "  Index:    {}", abs.index())?;
        Ok(())
    }

    fn obs_from_int(value: i64) -> Result<(), Box<dyn std::error::Error>> {
        writeln!(std::io::stdout(), "Observation({value})")?;
        if let Ok(obs) = std::panic::catch_unwind(|| Observation::from(value)) {
            writeln!(std::io::stdout(), "  Display:  {obs}")?;
            writeln!(std::io::stdout(), "  Street:   {}", obs.street())?;
            writeln!(std::io::stdout(), "  i64:      {}", i64::from(obs))?;
            Ok(())
        } else {
            writeln!(std::io::stdout(), "  Error: Invalid observation encoding (assertions failed)")?;
            writeln!(std::io::stdout(), "  Note: Observations require valid poker hand representations")?;
            Ok(())
        }
    }

    fn isomorphism(value: i64) -> Result<(), Box<dyn std::error::Error>> {
        writeln!(std::io::stdout(), "Isomorphism({value})")?;
        if let Ok((iso, obs)) = std::panic::catch_unwind(|| {
            let iso = Isomorphism::from(value);
            let obs = Observation::from(iso);
            (iso, obs)
        }) {
            writeln!(std::io::stdout(), "  Observation: {obs}")?;
            writeln!(std::io::stdout(), "  Street:      {}", obs.street())?;
            writeln!(std::io::stdout(), "  i64:         {}", i64::from(iso))?;
            Ok(())
        } else {
            writeln!(std::io::stdout(), "  Error: Invalid isomorphism encoding (assertions failed)")?;
            writeln!(std::io::stdout(), "  Note: Isomorphisms require valid poker hand representations")?;
            Ok(())
        }
    }

    async fn mechinterp(&self, target: String) -> Result<(), Box<dyn std::error::Error>> {
        if let Ok(obs) = Observation::try_from(target.as_str()) {
            writeln!(std::io::stdout(), "{}", self.0.abs_gloss(self.0.obs_to_abs(obs).await?).await?)?;
            return Ok(());
        }
        if let Ok(abs) = Abstraction::try_from(target.as_str()) {
            writeln!(std::io::stdout(), "{}", self.0.abs_gloss(abs).await?)?;
            return Ok(());
        }
        Err("invalid mechinterp target".into())
    }

    async fn scoreboard(&self) -> Result<(), Box<dyn std::error::Error>> {
        use daybook::Scoreboard;
        let ranked = self.0.client().leaderboard().await;
        if ranked.is_empty() {
            writeln!(std::io::stdout(), "no benchmark or litmus results recorded yet")?;
        } else {
            writeln!(std::io::stdout(), "{}", daybook::Standing::render(&ranked))?;
        }
        Ok(())
    }
}
