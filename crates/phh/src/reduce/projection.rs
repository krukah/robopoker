//! Standing a heads-up preflop in for a multiway one.
//!
//! [`crate::reduce`] establishes that a hand's postflop *shape* is ours. Its preflop is not: a
//! 6-max betting round has folds, callers and dead blinds that have no heads-up analogue, and
//! our blueprint's information sets are keyed on the edge path that led to the node. So the
//! preflop has to be replaced, not translated.

use crate::*;
use deuce::*;
use kicker::*;
use pokerkit::*;

/// A heads-up preflop path standing in for a multiway one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Projection {
    actions: Vec<Action>,
    pot: Chips,
    target: Chips,
    raises: usize,
    aggressor: Option<Turn>,
}

impl Projection {
    /// The substituted preflop, ready to prefix a [`Witness`]'s action list.
    pub fn actions(&self) -> &[Action] {
        &self.actions
    }

    /// Pot at the flop, in engine chips.
    pub fn pot(&self) -> Chips {
        self.pot
    }

    /// Pot we were aiming for, in engine chips.
    pub fn target(&self) -> Chips {
        self.target
    }

    /// Raises along this path. Stands in for how contested the pot got.
    pub fn raises(&self) -> usize {
        self.raises
    }

    /// Who took the last preflop aggression, if anyone.
    pub fn aggressor(&self) -> Option<Turn> {
        self.aggressor
    }

    /// Pot error as a fraction of the pot being stood in for.
    ///
    /// The honest measure of the substitution: postflop play keys on the stack-to-pot ratio, so
    /// a 2bb miss on a 40bb pot is a far smaller lie than a 2bb miss on a 5bb one.
    ///
    /// Part of the residual is dead money, which our pot structurally cannot hold: a folded
    /// blind sits in the real pot, and both our players are live.
    pub fn skew(&self) -> f64 {
        f64::from(self.pot() - self.target()) / f64::from(self.target().max(1))
    }
}

impl Projection {
    /// Picks the heads-up preflop that best stands in for `reduction`.
    ///
    /// The in-position seat plays the button (`Choice(0)`, which posts the small
    /// blind and acts last postflop) and the out-of-position seat plays the big
    /// blind, matching the ordering [`Project::shape`](crate::Project::shape) established.
    pub fn project(reduction: &Reduction, bblind: Amount) -> Option<Projection> {
        let target =
            Chips::try_from(i64::from(reduction.pot()) * i64::from(B_BLIND) / i64::from(bblind.max(1))).ok()?;
        let aggressor = reduction.aggressor().map(|seat| match seat {
            seat if seat == reduction.seats().ip() => Turn::Choice(0),
            _ => Turn::Choice(1),
        });
        // Lead first, size second, contest last — see the module docs.
        Projection::candidates()
            .iter()
            .min_by_key(|c| {
                (
                    usize::from(c.aggressor() != aggressor),
                    (c.pot() - target).unsigned_abs(),
                    c.raises().abs_diff(reduction.depth()),
                )
            })
            .map(|c| Projection { target, ..c.clone() })
    }

    /// Every heads-up preflop path that reaches a flop, walked off the live grid.
    pub(super) fn candidates() -> &'static [Projection] {
        static PATHS: std::sync::OnceLock<Vec<Projection>> = std::sync::OnceLock::new();
        PATHS.get_or_init(|| {
            let mut found = Vec::new();
            Projection::walk(Game::root(), Vec::new(), 0, None, &mut found);
            found
        })
    }

    /// Depth-first over preflop decisions, collecting the paths that see a flop.
    ///
    /// Folds are skipped — a folded preflop never reaches the postflop decision we
    /// are trying to reconstruct.
    fn walk(game: Game, actions: Vec<Action>, raises: usize, aggressor: Option<Turn>, found: &mut Vec<Projection>) {
        match game.turn() {
            Turn::Chance => found.push(Projection {
                pot: game.pot(),
                target: 0,
                actions,
                raises,
                aggressor,
            }),
            Turn::Terminal => {}
            Turn::Choice(seat) => {
                let passive = if game.may_check() { Action::Check } else { Action::Call(game.to_call()) };
                if let Ok(next) = game.try_apply(passive) {
                    let mut path = actions.clone();
                    path.push(passive);
                    Projection::walk(next, path, raises, aggressor, found);
                }
                for edge in Edge::raises(Street::Pref, raises) {
                    let action = game.snap(game.actionize(edge));
                    let Ok(next) = game.try_apply(action) else {
                        continue;
                    };
                    let mut path = actions.clone();
                    path.push(action);
                    Projection::walk(next, path, raises + 1, Some(Turn::Choice(seat)), found);
                }
            }
        }
    }
}
