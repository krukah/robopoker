//! Local best response, held against the exact one that Leduc is small enough to work out.

use super::audit::*;
use super::blur::*;
use crate::*;
use lbr::*;
use mccfr::units::Utility;
use mccfr::*;
use subgame::*;

type Trainer<N> = Tabular<N, FlooredRegret, LinearWeight, ExternalSampling, 1>;

/// A blueprint against its local best response, over every deal and either seat.
struct Probe<'blueprint, P>(&'blueprint P);

impl<P> Probe<'_, P>
where
    P: Clock<F = LeducInfo> + Sync,
{
    /// What the response wins, as the mean over seats that [`Equilibrium::exploitability`] is.
    fn local(&self) -> Utility {
        let hands = LeducGame::all_roots()
            .flat_map(|root| [0, 1].map(|seat| self.worth(&Line::new(LeducTurn::Player(seat), root, []))))
            .collect::<Vec<_>>();
        hands.iter().sum::<Utility>() / hands.len() as Utility
    }

    fn worth(&self, line: &Line<LeducGame>) -> Utility {
        let game = line.head();
        let next = |edge| {
            self.worth(&Line::new(line.hero(), line.root(), line.edges().iter().copied().chain(std::iter::once(edge))))
        };
        match game.turn() {
            LeducTurn::Terminal => game.payoff(line.hero()),
            LeducTurn::Chance => game.deals().map(next).sum::<Utility>() / game.deals().count() as Utility,
            turn if turn == line.hero() => next(self.response(line)),
            LeducTurn::Player(_) => self
                .0
                .averaged_strategy(&LeducEncoder.encode(&game, std::iter::empty()))
                .iter()
                .map(|Scored(edge, policy)| policy * next(*edge))
                .sum(),
        }
    }

    fn response(&self, line: &Line<LeducGame>) -> LeducEdge {
        LocalResponse::<_, 1>::new(
            Trained::new(&LeducEncoder, self.0),
            Entry::cut(line, line.edges().len()),
            LeducEncoder.ranges(self.0, line),
        )
        .respond(LeducEncoder.encode(&line.head(), std::iter::empty()).menu(), &mut rand::rng())
    }
}

/// A lower bound at any stage of training, and not a loose one.
#[test]
fn a_local_response_wins_most_of_what_the_best_one_does() {
    [0, 1 << 8, 1 << 12, 1 << 15].into_iter().for_each(|trees| {
        let blueprint = Trainer::<LeducEncoder>::default().solve(trees);
        let probe = Probe(blueprint.profile());
        let (local, best) = (probe.local(), Audit::worst(blueprint.profile()));
        assert!(local <= best + 1e-4, "after {trees} trees it wins {local:.4}, over {best:.4}");
        assert!(local >= best / 2., "after {trees} trees it wins {local:.4}, of {best:.4}");
    });
}

/// A best response held to the blueprint's buckets finds little to win where one that sees its own
/// cards wins a lot.
#[test]
fn a_local_response_sees_what_the_buckets_hide() {
    let blueprint = Trainer::<Blur>::default().solve(1 << 15);
    let ref view = View::<_, Blur>::new(Frozen::from(blueprint.profile()));
    let (hidden, local, best) = (blueprint.exploitability(), Probe(view).local(), Audit::worst(view));
    assert!(local <= best + 1e-4, "it wins {local:.4}, over {best:.4}");
    assert!(local > 2. * hidden, "it wins {local:.4}, where the buckets show {hidden:.4}");
}
