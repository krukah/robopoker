//! A bot that searches every decision, written out in full so that its worst case can be worked out.

use super::audit::*;
use super::blur::*;
use crate::*;
use exact::*;
use mccfr::units::Mass;
use mccfr::units::Utility;
use mccfr::*;
use nesting::*;
use subgame::*;

type Study<'blueprint, P> = SubgameSolver<Exact<Nest<Trained<'blueprint, LeducEncoder, P>>, ByBucket>, 1>;
/// How likely each hand was to do what was done, after so many decisions.
type Page = (usize, Posterior<Card>);

/// Searches with so many `trees`, from the start of the round if it `rewinds` and from its decision if
/// not. It ranges itself by its own searches if it `remembers` them, and by the blueprint if not.
struct Searcher<'blueprint, P> {
    blueprint: &'blueprint P,
    trees: usize,
    seed: u64,
    remembers: bool,
    rewinds: bool,
}

impl<'blueprint, P> Searcher<'blueprint, P>
where
    P: Clock<F = LeducInfo> + Sync,
{
    fn blueprint(&self) -> &'blueprint P {
        self.blueprint
    }

    fn trees(&self) -> usize {
        self.trees
    }

    fn seed(&self) -> u64 {
        self.seed
    }

    fn remembers(&self) -> bool {
        self.remembers
    }

    fn rewinds(&self) -> bool {
        self.rewinds
    }

    /// What it plays with every hand, from either seat, whatever the other does.
    fn strategy(&self) -> Book<LeducInfo> {
        Book::new(
            1,
            [0, 1]
                .into_iter()
                .flat_map(|seat| [Rank::J, Rank::Q, Rank::K].map(|rank| (seat, rank)))
                .filter_map(|(seat, rank)| {
                    LeducGame::all_roots()
                        .find(|root| root.hole_rank(seat) == rank && root.hole_rank(1 - seat) != rank)
                        .map(|root| (seat, root))
                })
                .flat_map(|(seat, root)| self.explore(&Line::new(LeducTurn::Player(seat), root, []), &[]))
                .collect(),
        )
    }

    fn explore(&self, line: &Line<LeducGame>, pages: &[Page]) -> Vec<(LeducInfo, Table<LeducEdge>)> {
        let game = line.head();
        let next = |edge| Line::new(line.hero(), line.root(), line.edges().iter().copied().chain([edge]));
        let info = LeducEncoder.encode(&game, std::iter::empty());
        match game.turn() {
            LeducTurn::Terminal => Vec::new(),
            LeducTurn::Chance => game.deals().flat_map(|deal| self.explore(&next(deal), pages)).collect(),
            turn if turn == line.hero() => {
                let ref study = self.study(line, &pages.iter().filter(|_| self.remembers()).cloned().collect());
                std::iter::once((info, Self::table(study, LeducEncoder.held(&game, turn))))
                    .chain(info.menu().flat_map(|edge| {
                        self.explore(&next(edge), &[pages, &[Self::page(study, line, edge)]].concat())
                    }))
                    .collect()
            }
            LeducTurn::Player(_) => info.menu().flat_map(|edge| self.explore(&next(edge), pages)).collect(),
        }
    }

    fn study(&self, line: &Line<LeducGame>, diary: &Diary<Card>) -> Study<'blueprint, P> {
        let steps = line
            .edges()
            .iter()
            .rposition(|edge| !self.rewinds() || matches!(edge, LeducEdge::Deal(_)))
            .map_or(0, |last| last + 1);
        let cut = Entry::cut(line, steps);
        let entry = NestGame::entry(
            cut.past(),
            Line::new(
                line.hero(),
                NestGame::from(Twin::from(cut.root())),
                cut.line().edges().iter().copied().map(NestEdge::Game),
            ),
        );
        let ref start = Line::new(line.hero(), line.root(), line.edges()[..steps].iter().copied());
        Exact::new(
            Nest::new(Trained::new(&LeducEncoder, self.blueprint()), &entry),
            &entry.root(),
            diary.ranges(&LeducEncoder, self.blueprint(), start),
        )
        .enter(entry, Seed::from(self.seed()))
        .solve(self.trees())
    }

    fn table(study: &Study<'blueprint, P>, hand: Card) -> Table<LeducEdge> {
        study
            .strategy(study.source().sight(hand))
            .map(|Scored(edge, policy)| {
                Learned(edge.canonical::<LeducGame>(), Encounter::new(Mass::from(policy), 0.0, 0.0, 1))
            })
            .collect()
    }

    fn page(study: &Study<'blueprint, P>, line: &Line<LeducGame>, edge: LeducEdge) -> Page {
        (
            line.steps(line.root())
                .filter(|Played(game, _)| !game.turn().is_chance())
                .count(),
            study
                .source()
                .hands()
                .flat_map(|(hand, secret)| study.strategy(secret).map(move |mix| (hand, mix)))
                .filter(|(_, Scored(taken, _))| taken.canonical::<LeducGame>() == edge)
                .map(|(hand, Scored(_, policy))| Scored(hand, policy))
                .collect(),
        )
    }

    /// What a best response wins off `blueprint`, and off three searches over it: one from its
    /// decision that forgets what it played, one that remembers, and one from the round that does.
    fn trial(blueprint: &'blueprint P, seed: u64) -> [Utility; 4] {
        let worst = |rewinds, remembers| {
            let searcher = Self {
                blueprint,
                trees: 1 << 11,
                seed,
                remembers,
                rewinds,
            };
            Audit::worst(&searcher.strategy())
        };
        [
            Audit::worst(blueprint),
            worst(false, false),
            worst(false, true),
            worst(true, true),
        ]
    }
}

/// A best response would find any decision left out, and win off the uniform play it reads as.
#[test]
fn a_strategy_leaves_no_decision_out() {
    let trained = Blueprint::default().solve(1 << 8);
    let blueprint = trained.profile();
    let searcher = Searcher {
        blueprint,
        trees: 1,
        seed: 0,
        remembers: true,
        rewinds: true,
    };
    let strategy = searcher.strategy();
    TreeBuilder::<_, _, VanillaSampling>::new(&LeducEncoder, blueprint, LeducGame::exploitability_root(), 0)
        .build()
        .all()
        .filter(|node| matches!(node.game().turn(), LeducTurn::Player(_)))
        .map(|node| *node.info())
        .for_each(|info| assert!(info.menu().any(|edge| strategy.cum_visits(&info, &edge) > 0), "{info:?}"));
}

/// The seat that searched is ranged by what it played, and the other by the blueprint.
#[test]
fn a_search_starts_from_what_the_last_one_played() {
    let trained = Blueprint::default().solve(1 << 8);
    let blueprint = trained.profile();
    let searcher = Searcher {
        blueprint,
        trees: 1 << 8,
        seed: 0,
        remembers: true,
        rewinds: false,
    };
    let (hero, villain) = (LeducTurn::Player(0), LeducTurn::Player(1));
    let line = |edges: &[LeducEdge]| Line::new(hero, LeducGame::root(), edges.iter().copied());
    let ref start = line(&[]);
    let page = Searcher::page(&searcher.study(start, &Diary::default()), start, LeducEdge::Raise);
    let ref raised = line(&[LeducEdge::Raise, LeducEdge::Raise]);
    let study = searcher.study(raised, &std::iter::once(page.clone()).collect());
    let theirs = LeducEncoder.range(blueprint, raised, villain);
    study.source().ranges().for_each(|Range(turn, held)| {
        let expected = if turn == hero { &page.1 } else { &theirs }
            .clone()
            .project(|card| study.source().sight(card));
        held.iter()
            .for_each(|Scored(secret, reach)| assert!((reach - expected.mass(&secret)).abs() < 1e-6));
    });
}

// lint:allow(test-ignore) prints a diagnostic table, run by hand
/// The mean [`Searcher::trial`] over 12 blueprints of each kind.
#[test]
#[ignore = "diagnostic: prints the exploitability table"]
#[allow(clippy::print_stdout)]
fn exploitability_table() {
    let row = |name: &str, trial: fn(u64) -> [Utility; 4]| {
        let trials = std::thread::scope(|scope| {
            (0..12)
                .map(|seed| scope.spawn(move || trial(seed)))
                .collect::<Vec<_>>()
                .into_iter()
                .map(|run| run.join().expect("a trial"))
                .collect::<Vec<_>>()
        });
        let [lookup, forgets, remembers, rewinds] =
            [0, 1, 2, 3].map(|nth| trials.iter().map(|trial| trial[nth]).sum::<Utility>() / trials.len() as Utility);
        println!(
            "{name:<8} looks up {lookup:.2}  forgets {forgets:.2}  remembers {remembers:.2}  rewinds {rewinds:.2}"
        );
    };
    row("2^9", |seed| Searcher::trial(Blueprint::default().solve(1 << 9).profile(), seed));
    row("2^12", |seed| Searcher::trial(Blueprint::default().solve(1 << 12).profile(), seed));
    row("2^15", |seed| Searcher::trial(Blueprint::default().solve(1 << 15).profile(), seed));
    row("blurred", |seed| {
        let blurred = Tabular::<Blur, FlooredRegret, LinearWeight, ExternalSampling, 1>::default().solve(1 << 14);
        Searcher::trial(&View::<_, Blur>::new(Frozen::from(blurred.profile())), seed)
    });
}
