#![doc = include_str!("../doc/project.md")]

use crate::*;
use deuce::*;

/// Namespace for the project routines.
pub struct Project;

impl Project {
    /// Classifies a replayed hand.
    ///
    /// Needs the [`Outcome`] rather than just the [`Record`] because who was still
    /// live at the flop is a replay fact, not a syntactic one.
    pub fn shape(record: &Record, outcome: &Outcome) -> Shape {
        let blinds = record.blinds();
        match outcome.flopped() {
            [] | [_] => Shape::Preflop,
            [a, b] => {
                let forced = |i: usize| blinds.get(i).copied().unwrap_or(0) > 0;
                // Heads-up already has the right order; only a multiway pot can
                // strand both blinds together and invert it.
                if record.n() > 2 && forced(*a) && forced(*b) {
                    Shape::Inverted
                } else {
                    Shape::HeadsUp(Seats::new(*a, *b))
                }
            }
            many => Shape::Multiway(many.len()),
        }
    }

    /// Extracts the projection inputs for a hand that reduces to our tree.
    ///
    /// Returns `None` for shapes that do not reduce.
    pub fn reduce(record: &Record, outcome: &Outcome) -> Option<Reduction> {
        let seats = Project::shape(record, outcome).seats()?;
        let preflop = outcome
            .nodes()
            .iter()
            .take_while(|n| n.street() == Street::Pref)
            .collect::<Vec<_>>();
        let flop = outcome.nodes().iter().find(|n| n.street() == Street::Flop)?;
        let contributed = |seat: usize| {
            preflop
                .iter()
                .filter(|n| n.seat() == seat)
                .map(|n| n.stake() + n.put())
                .max()
                .unwrap_or_else(|| record.blinds().get(seat).copied().unwrap_or(0))
        };
        Some(Reduction::new(
            seats,
            flop.pot(),
            flop.pot() - contributed(seats.oop()) - contributed(seats.ip()),
            preflop.iter().filter(|n| matches!(n.step(), Step::BetTo(_, _))).count(),
            preflop
                .iter()
                .rev()
                .find(|n| matches!(n.step(), Step::BetTo(_, _)))
                .copied()
                .map(Node::seat),
            record
                .starting_stacks()
                .get(seats.oop())
                .copied()
                .unwrap_or(0)
                .saturating_sub(contributed(seats.oop()))
                .min(
                    record
                        .starting_stacks()
                        .get(seats.ip())
                        .copied()
                        .unwrap_or(0)
                        .saturating_sub(contributed(seats.ip())),
                ),
        ))
    }
}
