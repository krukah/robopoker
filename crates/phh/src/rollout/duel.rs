#![doc = include_str!("../doc/duel.md")]

use crate::*;
use deuce::*;
use kicker::*;
use pokerkit::*;
use rand::SeedableRng;

/// A rollout that fails to advance this many times has hit a state the engine
/// and the grid disagree about. Well above the deepest line our tree can hold,
/// so tripping it is a bug rather than a long hand.
pub(crate) const STEPS: usize = 64;

/// One logged decision, scored both ways over the same worlds.
#[derive(Debug, Clone, Copy)]
pub struct Duel {
    street: Street,
    played: Edge,
    chosen: Edge,
    theirs: Wager,
    ours: Wager,
}

impl Duel {
    pub fn street(&self) -> Street {
        self.street
    }

    /// The edge the logged action snapped to.
    pub fn played(&self) -> Edge {
        self.played
    }

    /// The edge our strategy leans on hardest here. Reporting only — the rollout
    /// draws from the whole distribution rather than playing this purely.
    pub fn chosen(&self) -> Edge {
        self.chosen
    }

    /// What the logged action was worth.
    pub fn theirs(&self) -> &Wager {
        &self.theirs
    }

    /// What our own action was worth.
    pub fn ours(&self) -> &Wager {
        &self.ours
    }

    /// Big blinds the logged decision gains over ours. Positive means the log
    /// out-decided us here.
    pub fn delta(&self) -> Utility {
        self.theirs().value() - self.ours().value()
    }
}

impl Duel {
    /// The strategy's chosen action when it has never seen the information set.
    ///
    /// Checking or calling is the least opinionated thing to do with no opinion, and
    /// [`Wager::misses`] counts every time it fires so the fallback can never quietly
    /// carry the result.
    pub(crate) fn shrug(game: &Game) -> Action {
        game.passive()
    }

    /// Chips as big blinds, the unit every value in this module is quoted in.
    pub(crate) fn bb(chips: Chips) -> Utility {
        Utility::from(chips) / Utility::from(B_BLIND)
    }

    /// Board cards on a complete runout.
    pub(super) fn full() -> usize {
        Street::Rive.n_board()
    }

    /// Draws `n` runouts consistent with what `spot` had seen, completing the log's board from the
    /// undealt remainder of the deck.
    ///
    /// Deterministic in `seed`: the same spot and seed always give the same worlds, so a rerun
    /// reproduces a number and — more importantly — the two branches of a [`Duel`] are played in
    /// identical cards.
    pub fn worlds(spot: &Spot, n: usize, seed: u64) -> Vec<World> {
        let known = spot.board().to_vec();
        if known.len() >= Duel::full() {
            return vec![World(known)];
        }
        let ref mut rng = rand::rngs::SmallRng::seed_from_u64(seed);
        let dead = spot
            .holes()
            .iter()
            .flat_map(|hole| Vec::<Card>::from(Hand::from(*hole)))
            .chain(known.iter().copied())
            .fold(Hand::empty(), |hand, card| Hand::add(hand, Hand::from(card)));
        let live = Vec::<Card>::from(dead.complement());
        (0..n.max(1))
            .map(|_| {
                World(
                    known
                        .iter()
                        .copied()
                        .chain(
                            rand::seq::index::sample(rng, live.len(), Duel::full() - known.len())
                                .into_iter()
                                .map(|i| live[i]),
                        )
                        .collect(),
                )
            })
            .collect()
    }

    /// Scores one logged decision against `oracle`, over `worlds`.
    ///
    /// The term where `a` is what they played is exactly zero — same action, same worlds, same
    /// random stream — and every other term is a difference of two rollouts through identical
    /// cards.
    pub fn play<O>(oracle: &O, spot: &Spot, worlds: &[World], seed: u64) -> Option<Duel>
    where
        O: Oracle,
    {
        let policy = oracle.policy(spot.witness());
        let game = spot.game();
        Some(Duel {
            street: spot.street(),
            played: spot.edge(),
            chosen: policy.favorite()?,
            theirs: Duel::wager(oracle, spot, worlds, seed, spot.played(), 1.0),
            ours: policy
                .edges()
                .map(|edge| Duel::wager(oracle, spot, worlds, seed, game.snap(game.actionize(edge)), policy.mass(edge)))
                .sum(),
        })
    }

    /// Plays `spot` out once per world, opening with `open`, weighted by `mass`.
    ///
    /// Every rollout of a spot runs on a stream keyed only by `(seed, world)` — never
    /// by which action opened it — so two branches that reach the same state see the
    /// same cards *and* the same choices, and cancel to the bit rather than to
    /// something merely small.
    pub(crate) fn wager<O>(
        oracle: &O,
        spot: &Spot,
        worlds: &[World],
        seed: u64,
        open: Action,
        mass: Probability,
    ) -> Wager
    where
        O: Oracle,
    {
        worlds
            .iter()
            .enumerate()
            .filter_map(|(i, world)| {
                Playout::new(spot, world)
                    .open(open)?
                    .run(oracle, &mut Duel::stream(seed, i))
            })
            .fold(Wager::default(), |mut wager, (value, misses)| {
                *wager.total_mut() += f64::from(mass) * f64::from(value);
                *wager.weight_mut() += f64::from(mass);
                *wager.worlds_mut() += 1;
                *wager.misses_mut() += misses;
                wager
            })
    }

    /// The random stream for one world of one spot. Deterministic in both, and
    /// deliberately blind to which action is being scored.
    fn stream(seed: u64, world: usize) -> rand::rngs::SmallRng {
        rand::rngs::SmallRng::seed_from_u64(seed ^ world as u64)
    }
}

#[cfg(any(test, feature = "fixtures"))]
impl Duel {
    /// A duel with this much to gain, for suites that need no rollout.
    pub fn synthetic(delta: Utility) -> Self {
        Self {
            street: Street::Flop,
            played: Edge::Check,
            chosen: Edge::Fold,
            theirs: Wager::new(f64::from(delta), 1.0, 1, 0),
            ours: Wager::default(),
        }
    }
}
