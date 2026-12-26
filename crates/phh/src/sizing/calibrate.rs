//! Tier 1: is our action abstraction the one a strong agent actually bets?
//!
//! Needs no blueprint and no engine replay — only [`Node`]s and the live grid constants. It
//! answers a question that is upstream of every strategy metric: if the sizes we trained on are
//! not the sizes that get played, translation eats the difference before the policy is ever
//! consulted.

use crate::*;
use deuce::*;
use kicker::*;
use pokerkit::*;

/// Relative distance within which an observed size counts as "on grid".
pub const NEAR: f64 = 0.15;

/// Namespace for the calibrate routines.
pub struct Calibrate;

impl Calibrate {
    /// Measures every raise in `nodes` against the live bet grid.
    ///
    /// `bblind` is the big blind at the log's own chip scale, used only for the
    /// preflop opening axis.
    pub fn calibrate<'nodes>(nodes: impl IntoIterator<Item = &'nodes Node>, bblind: Amount) -> Calibration {
        let mut cells = Street::all()
            .into_iter()
            .flat_map(|street| (0..=MAX_RAISE_REPEATS.min(2)).map(move |depth| Calibrate::cell(street, depth)))
            .collect::<Vec<_>>();
        nodes
            .into_iter()
            .filter(|node| matches!(node.step(), Step::BetTo(_, _)))
            .for_each(|node| {
                let depth = node.depth().min(2);
                let Some(cell) = cells
                    .iter_mut()
                    .find(|c| c.street() == node.street() && c.depth() == depth)
                else {
                    return;
                };
                match node.is_shove() {
                    true => *cell.shoves_mut() += 1,
                    false if cell.opening() => cell.observed_mut().push(node.bb_units(bblind)),
                    false => cell.observed_mut().push(node.pot_fraction()),
                }
            });
        for c in &mut cells {
            c.observed_mut().sort_by(f64::total_cmp);
        }
        Calibration::new(cells)
    }

    /// Builds an empty cell carrying the anchors the engine would offer there.
    fn cell(street: Street, depth: usize) -> Cell {
        Cell::new(
            street,
            depth,
            Edge::raises(street, depth)
                .map(|edge| (edge.ratio(), edge.to_string()))
                .collect(),
            matches!(Grid::at(street, depth), Grid::Opening(_)),
            Vec::new(),
            0,
        )
    }
}
