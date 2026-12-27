//! One subgame solve's output — the refined policy and each action's value, plus what it took to
//! get them.
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::time::Duration;

use deuce::Hole;
use exact::Grain;
use kicker::*;
use mccfr::Clock;
use mccfr::Diary;
use mccfr::Posterior;
use mccfr::Scored;
use mccfr::Solver;
use mccfr::Spent;
use nlhe::*;
use pokerkit::Probability;
use pokerkit::Utility;
use subgame::Harvested;
use subgame::Reaped;
use subgame::Seed;
use vitals::KeyValue;

pub struct Solved {
    iterations: usize,
    elapsed: Duration,
    visits: u64,
    regret: Utility,
    policy: BTreeMap<Edge, Probability>,
    values: BTreeMap<Edge, Utility>,
    takers: BTreeMap<Edge, Posterior<Hole>>,
}

impl Solved {
    /// Solves the decision `recall` has come to until `deadline`, telling hands apart at grain `G`.
    #[tracing::instrument(skip_all, name = "subgame.solve", fields(
        seed = ?seed,
        iterations = tracing::field::Empty,
        visits = tracing::field::Empty,
        regret = tracing::field::Empty,
    ))]
    pub fn live<H, G>(
        model: &Flagship<H>,
        diary: &Diary<Hole>,
        recall: &Witness,
        seed: Seed,
        deadline: Duration,
    ) -> Option<Self>
    where
        H: Hindsight,
        G: Grain,
    {
        let mut solver = model.encoder().live::<_, G>(model.profile(), diary, recall, seed);
        let spent = solver.spend(deadline);
        let span = tracing::Span::current();
        span.record("iterations", spent.iterations());
        solver
            .harvest(solver.source().sight(Hole::from(recall.seen())))
            .map(|ref harvest| Self::new(&spent, harvest, Self::poll(&solver)))
            .inspect(|solved| {
                span.record("visits", solved.visits());
                span.record("regret", solved.regret());
            })
    }

    fn new(spent: &Spent, harvest: &Harvested<LiveEdge>, takers: BTreeMap<Edge, Posterior<Hole>>) -> Self {
        Self {
            iterations: spent.iterations(),
            elapsed: spent.elapsed(),
            visits: harvest.visits(),
            regret: harvest.regret(),
            policy: Self::choices(harvest, Reaped::policy),
            values: Self::choices(harvest, Reaped::value),
            takers,
        }
    }

    /// How likely each hand the hero could hold is to take each edge.
    fn poll<P, H, G>(solver: &LiveSolver<'_, P, H, G>) -> BTreeMap<Edge, Posterior<Hole>>
    where
        P: Clock<F = NlheInfo<H>> + Sync,
        H: Hindsight,
        G: Grain,
    {
        solver
            .source()
            .hands()
            .flat_map(|(hand, secret)| solver.strategy(secret).map(move |mix| (hand, mix)))
            .filter_map(|(hand, Scored(edge, policy))| Some((Edge::from(edge.game()?), Scored(hand, policy))))
            .fold(BTreeMap::new(), |mut takers, (edge, Scored(hand, policy))| {
                takers
                    .entry(edge)
                    .or_insert_with(Posterior::default)
                    .accumulate(hand, policy);
                takers
            })
    }

    /// What the solve learned of each edge a player may take. Leaving the grid is only ever done to
    /// the hero.
    fn choices<V>(harvest: &Harvested<LiveEdge>, read: fn(&Reaped<LiveEdge>) -> V) -> BTreeMap<Edge, V> {
        harvest
            .iter()
            .filter_map(|reaped| Some((Edge::from(reaped.edge().game()?), read(reaped))))
            .collect()
    }

    pub fn iterations(&self) -> usize {
        self.iterations
    }

    pub fn elapsed(&self) -> Duration {
        self.elapsed
    }

    /// Times the solve came to the decision with the hero's hand.
    pub fn visits(&self) -> u64 {
        self.visits
    }

    /// `Σ max(0, r)` over the mean regrets of the decision's edges.
    pub fn regret(&self) -> Utility {
        self.regret
    }

    pub fn policy(&self) -> &BTreeMap<Edge, Probability> {
        &self.policy
    }

    /// Each edge's mean value over the solve, on a scale shared only within this info set.
    pub fn values(&self) -> &BTreeMap<Edge, Utility> {
        &self.values
    }

    fn takers(&self) -> &BTreeMap<Edge, Posterior<Hole>> {
        &self.takers
    }

    /// How likely each hand is to take one of the edges that `leads` there.
    pub fn reach<F>(&self, leads: F) -> Posterior<Hole>
    where
        F: Fn(Edge) -> bool,
    {
        self.takers()
            .iter()
            .filter(|(edge, _)| leads(**edge))
            .flat_map(|(_, hands)| hands.iter())
            .collect()
    }

    /// Reports a decision `variant` is about to play from this solve, and how far that is from what the
    /// `blueprint` would have played.
    pub fn emit(&self, variant: &'static str, recall: &Witness, blueprint: &BTreeMap<Edge, Probability>) {
        let game = recall.head();
        let relative = self.regret() / Utility::from(game.pot().max(1));
        let deviation = self.deviation(recall, blueprint);
        let ref labels = [
            KeyValue::new("variant", variant),
            KeyValue::new("street", game.street().to_string()),
        ];
        let metrics = vitals::metrics::Handles::get();
        metrics.subgame_decisions().add(1, labels);
        metrics.subgame_iterations().record(self.iterations() as u64, labels);
        metrics
            .subgame_decision_ms()
            .record(self.elapsed().as_secs_f64() * 1000.0, labels);
        metrics.subgame_relative_regret().record(f64::from(relative), labels);
        metrics.subgame_policy_deviation().record(f64::from(deviation), labels);
        tracing::debug!(
            variant,
            street = %game.street(),
            iterations = self.iterations(),
            elapsed_ms = self.elapsed().as_millis() as u64,
            visits = self.visits(),
            pot = i64::from(game.pot()),
            relative = f64::from(relative),
            blueprint = ?blueprint,
            refined = ?self.policy(),
            "subgame decision",
        );
    }

    /// L1 distance between this policy and the `blueprint`'s, by what they play.
    fn deviation(&self, recall: &Witness, blueprint: &BTreeMap<Edge, Probability>) -> Probability {
        let [ref ours, ref theirs] = [self.policy(), blueprint].map(|policy| recall.merge(policy.clone()));
        let mass = |policy: &BTreeMap<Edge, Probability>, edge| policy.get(edge).copied().unwrap_or(0.0);
        ours.keys()
            .chain(theirs.keys())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .map(|edge| (mass(ours, edge) - mass(theirs, edge)).abs())
            .sum()
    }
}
