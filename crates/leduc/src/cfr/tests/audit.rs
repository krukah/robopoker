//! Re-solves Leduc spots where the hero faces a bet, and holds the re-solved policy against the
//! blueprint's and against exact action values: the villain drawn from its blueprint reach along
//! the prefix, both seats on the blueprint after the entry.

use crate::*;
use mccfr::*;
use pokerkit::*;
use std::collections::BTreeMap;
use subgame::*;

type Blueprint = Tabular<LeducEncoder, FlooredRegret, LinearWeight, ExternalSampling, 1>;

const TRAIN: usize = 1 << 18;
const SOLVE: usize = 1 << 15;
const RUNS: usize = 4;
const SPOTS: [&[LeducEdge]; 3] = [
    &[LeducEdge::Raise],
    &[LeducEdge::Check, LeducEdge::Raise],
    &[LeducEdge::Raise, LeducEdge::Raise],
];

/// One spot: a hero card facing the bet that ends `prefix`.
struct Audit<'blueprint> {
    blueprint: &'blueprint Blueprint,
    prefix: &'blueprint [LeducEdge],
    hero: Card,
}

impl<'blueprint> Audit<'blueprint> {
    fn new(blueprint: &'blueprint Blueprint, prefix: &'blueprint [LeducEdge], hero: Card) -> Self {
        Self {
            blueprint,
            prefix,
            hero,
        }
    }

    fn blueprint(&self) -> &'blueprint Blueprint {
        self.blueprint
    }

    fn prefix(&self) -> &'blueprint [LeducEdge] {
        self.prefix
    }

    fn hero(&self) -> Card {
        self.hero
    }

    fn info(game: &LeducGame) -> LeducInfo {
        Composite::new(LeducEncoder.public(game, std::iter::empty()), LeducEncoder.secret(game))
    }

    /// The seat acting after the prefix, and the round-1 root dealing it the hero's card.
    fn root(&self, villain: Card) -> (usize, LeducGame) {
        let probe = self
            .prefix()
            .iter()
            .fold(LeducGame::all_roots().next().expect("roots"), |g, e| g.apply(*e));
        let LeducTurn::Player(seat) = probe.turn() else {
            unreachable!("spots end on a decision")
        };
        let root = LeducGame::all_roots()
            .find(|g| g.hole_card(seat) == self.hero() && g.hole_card(1 - seat) == villain)
            .expect("distinct cards");
        (seat, root)
    }

    fn entry(&self, villain: Card) -> (usize, LeducGame) {
        let (seat, root) = self.root(villain);
        (seat, self.prefix().iter().fold(root, |g, e| g.apply(*e)))
    }

    /// The seat acting after the prefix, and the line that led to it.
    fn line(&self) -> (usize, Line<LeducGame>) {
        let villain = Card::ALL
            .into_iter()
            .find(|c| *c != self.hero())
            .expect("a second card");
        let (seat, root) = self.root(villain);
        (seat, Line::new(LeducTurn::Player(seat), root, self.prefix().iter().copied()))
    }

    /// The villain's cards, weighted by their blueprint reach along the prefix.
    fn range(&self) -> Vec<Scored<Card>> {
        let (seat, line) = self.line();
        LeducEncoder
            .range(self.blueprint().profile(), &line, LeducTurn::Player(1 - seat))
            .into_iter()
            .collect()
    }

    /// `seat`'s ranks as the other side sees them.
    fn holder<const W: usize>(&self, seat: usize) -> HolderOf<LeducEncoder, W> {
        let turn = LeducTurn::Player(seat);
        Holder::new(
            turn,
            LeducEncoder
                .posterior(self.blueprint().profile(), &self.line().1, turn)
                .partition(),
        )
    }

    /// Each action's exact value to the hero at the entry.
    fn exact(&self) -> BTreeMap<LeducEdge, Utility> {
        let range = self.range();
        let total = range.iter().map(|Scored(_, p)| p).sum::<Probability>();
        Self::info(&self.entry(range[0].0).1)
            .public()
            .menu()
            .map(|edge| {
                let ev = range
                    .iter()
                    .map(|Scored(c, p)| {
                        let (seat, game) = self.entry(*c);
                        p * LeducEncoder.value(self.blueprint().profile(), game.apply(edge), LeducTurn::Player(seat))
                    })
                    .sum::<Utility>();
                (edge, ev / total)
            })
            .collect()
    }

    fn policy(&self) -> BTreeMap<LeducEdge, Probability> {
        let info = Self::info(&self.entry(self.range()[0].0).1);
        info.public()
            .menu()
            .map(|e| (e, self.blueprint().profile().averaged_policy(&info, &e)))
            .collect()
    }

    /// The re-solved policy at the hero's entry info, as live play reads it, over `RUNS` solves.
    fn resolve<const W: usize>(&self) -> BTreeMap<LeducEdge, Probability> {
        let range = self.range();
        let (seat, entry) = self.entry(range[0].0);
        (0..RUNS)
            .map(|_| {
                SubGameSolver::<W, 1, _>::new(
                    self.blueprint(),
                    self.holder(seat),
                    self.holder(1 - seat),
                    CfrRecall::new(Replay::<LeducGame>::trace(self.prefix().iter().copied()), entry),
                )
                .solve(SOLVE)
                .harvest(Self::info(&entry))
            })
            .flat_map(|harvest| harvest.iter().copied().collect::<Vec<_>>())
            .fold(BTreeMap::new(), |mut acc, reaped| {
                *acc.entry(reaped.edge()).or_default() += reaped.policy() / RUNS as Probability;
                acc
            })
    }

    fn row(policy: &BTreeMap<LeducEdge, Probability>) -> String {
        policy
            .iter()
            .map(|(e, p)| format!("{e}:{:>3.0}", p * 100.0))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// Re-solves keep the blueprint's shape: K never folds, and the weaker the card the more it
/// folds. A deal valued as a leaf, from the last actor's seat, broke both.
#[test]
fn resolve_folds_by_strength() {
    let ref blueprint = Blueprint::default().solve(TRAIN);
    let prefix: &[LeducEdge] = &[LeducEdge::Raise];
    let folds = [Card::ALL[0], Card::ALL[2], Card::ALL[4]]
        .map(|hero| Audit::new(blueprint, prefix, hero).resolve::<1>()[&LeducEdge::Fold]);
    assert!(folds[2] < 0.02, "K folds {:.2}", folds[2]);
    assert!(folds[0] > folds[1] && folds[1] + 0.01 > folds[2], "folds not monotone in strength: {folds:?}");
}

/// Drawn uniformly instead of by reach, the villain folds enough that J bluffs. Some blueprints
/// leave J's call as good as its fold, so the rest is judged by value.
#[test]
fn resolve_draws_villain_by_reach() {
    let ref blueprint = Blueprint::default().solve(TRAIN);
    let audit = Audit::new(blueprint, &[LeducEdge::Raise], Card::ALL[0]);
    let (exact, policy) = (audit.exact(), audit.resolve::<1>());
    let best = exact.values().copied().fold(Utility::NEG_INFINITY, Utility::max);
    let loss = best - policy.iter().map(|(edge, p)| p * exact[edge]).sum::<Utility>();
    assert!(policy[&LeducEdge::Raise] < 0.15, "J raises {:.2}", policy[&LeducEdge::Raise]);
    assert!(loss < 0.05, "J gives up {loss:.3} against its best action: {}", Audit::row(&policy));
}

// lint:allow(test-ignore) prints a diagnostic table, run by hand
/// Per spot and hero card: exact action values, the blueprint's policy, and the re-solve at one
/// and four worlds.
#[test]
#[ignore = "diagnostic: prints the re-solve table"]
#[allow(clippy::print_stdout)]
fn resolve_table() {
    let ref blueprint = Blueprint::default().solve(TRAIN);
    println!("blueprint exploitability {:.4}", blueprint.exploitability());
    for prefix in SPOTS {
        println!("\n== facing {}", prefix.iter().map(ToString::to_string).collect::<String>());
        for hero in [Card::ALL[0], Card::ALL[2], Card::ALL[4]] {
            let audit = Audit::new(blueprint, prefix, hero);
            let exact = audit
                .exact()
                .iter()
                .map(|(e, v)| format!("{e}:{v:+.2}"))
                .collect::<Vec<_>>();
            println!("{:?}  exact     {}", hero.rank(), exact.join(" "));
            println!("    blueprint {}", Audit::row(&audit.policy()));
            println!("    W=1       {}", Audit::row(&audit.resolve::<1>()));
            println!("    W=4       {}", Audit::row(&audit.resolve::<4>()));
        }
    }
}
