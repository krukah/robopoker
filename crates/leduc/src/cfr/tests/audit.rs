use crate::*;
use exact::*;
use mccfr::units::Probability;
use mccfr::units::Utility;
use mccfr::*;
use nesting::*;
use std::collections::BTreeMap;
use subgame::*;

pub type Blueprint = Tabular<LeducEncoder, FlooredRegret, LinearWeight, ExternalSampling, 1>;
/// The stack live play solves with.
pub type Stack<'blueprint, G> = Exact<Nest<Trained<'blueprint, LeducEncoder, Book<LeducInfo>>>, G>;
pub type Mix = BTreeMap<LeducEdge, Probability>;

/// One spot, a hero holding a known card at the end of a line, with every answer worked out: the
/// villain drawn from its blueprint reach along the line, both seats on the blueprint after it.
pub struct Audit<'blueprint> {
    blueprint: &'blueprint Blueprint,
    line: Line<LeducGame>,
}

impl Audit<'static> {
    /// One converged blueprint for every test that reads it.
    pub fn converged() -> &'static Blueprint {
        static BLUEPRINT: std::sync::LazyLock<Blueprint> =
            std::sync::LazyLock::new(|| Blueprint::default().solve(1 << 18));
        &BLUEPRINT
    }

    /// What a best response wins off `profile`, with every card told apart.
    pub fn worst<P>(profile: &P) -> Utility
    where
        P: Clock<F = LeducInfo> + Sync,
    {
        profile.exploitability(
            TreeBuilder::<_, _, VanillaSampling>::new(&LeducEncoder, profile, LeducGame::exploitability_root(), 0)
                .build(),
        )
    }
}

impl<'blueprint> Audit<'blueprint> {
    pub fn new(blueprint: &'blueprint Blueprint, played: &[LeducEdge], hero: Card) -> Self {
        LeducGame::all_roots()
            .map(|root| Line::new(LeducTurn::Player(played.len() % 2), root, played.iter().copied()))
            .find(|line| LeducEncoder.held(&line.root(), line.hero()) == hero)
            .map(|line| Self { blueprint, line })
            .expect("a deal gives the hero any card")
    }

    fn blueprint(&self) -> &'blueprint Blueprint {
        self.blueprint
    }

    pub fn line(&self) -> &Line<LeducGame> {
        &self.line
    }

    pub fn hand(&self) -> Card {
        LeducEncoder.held(&self.line().root(), self.line().hero())
    }

    fn villain(&self) -> LeducTurn {
        LeducTurn::Player(1 - self.line().edges().len() % 2)
    }

    /// Each action's exact value to the hero.
    pub fn exact(&self) -> BTreeMap<LeducEdge, Utility> {
        let range = LeducEncoder.range(self.blueprint().profile(), self.line(), self.villain());
        let value = |edge| {
            range
                .iter()
                .filter_map(|Scored(card, p)| Some((LeducEncoder.deal(&self.line().head(), self.villain(), card)?, p)))
                .map(|(game, p)| {
                    p * LeducEncoder.value(self.blueprint().profile(), Twin::from(game.apply(edge)), self.line().hero())
                })
                .sum::<Utility>()
                / range.total()
        };
        self.info().menu().map(|edge| (edge, value(edge))).collect()
    }

    /// What `mix` gives up against the best action.
    pub fn loss(&self, mix: &Mix) -> Utility {
        let exact = self.exact();
        exact.values().copied().fold(Utility::NEG_INFINITY, Utility::max)
            - mix.iter().map(|(edge, p)| p * exact[edge]).sum::<Utility>()
    }

    /// The blueprint's own answer.
    pub fn trained(&self) -> Mix {
        self.info()
            .menu()
            .map(|edge| (edge, self.blueprint().profile().averaged_policy(&self.info(), &edge)))
            .collect()
    }

    /// The spot as live play solves it, from the start of the round. The bet the hero faces was `off`
    /// the tree, or on it.
    pub fn stack<G>(&self, off: Option<()>, seed: u64) -> SubgameSolver<Stack<'blueprint, G>, 1>
    where
        G: Grain,
    {
        let ref start = Line::new(self.line().hero(), self.line().root(), []);
        let on = self.line().edges().len() - off.iter().count();
        let entry = NestGame::entry(
            &Prefix::default(),
            Line::new(
                self.line().hero(),
                NestGame::from(Twin::from(self.line().root())),
                self.line().edges()[..on]
                    .iter()
                    .copied()
                    .map(NestEdge::Game)
                    .chain(off.map(NestEdge::Off)),
            ),
        );
        Exact::new(
            Nest::new(Trained::from(self.blueprint()), &entry),
            &entry.root(),
            LeducEncoder.ranges(self.blueprint().profile(), start),
        )
        .enter(entry, Seed::from(seed))
    }

    /// The solved policy, averaged over a few seeds.
    pub fn resolve<G>(&self, off: Option<()>, trees: usize) -> Mix
    where
        G: Grain,
    {
        const RUNS: u64 = 4;
        (0..RUNS)
            .map(|seed| self.stack::<G>(off, seed).solve(trees))
            .map(|solver| solver.harvest(solver.source().sight(self.hand())).expect("a visit"))
            .flat_map(|harvest| {
                harvest
                    .iter()
                    .map(|reaped| (reaped.edge().canonical::<LeducGame>(), reaped.policy()))
                    .collect::<Vec<_>>()
            })
            .fold(Mix::new(), |mut mix, (edge, policy)| {
                *mix.entry(edge).or_default() += policy / RUNS as Probability;
                mix
            })
    }

    fn info(&self) -> LeducInfo {
        LeducEncoder.encode(&self.line().head(), std::iter::empty())
    }
}
