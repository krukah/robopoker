use super::*;
use deuce::Street;

/// Pluribus-inspired menus (Brown & Sandholm 2019): BB-relative preflop opens, then pot-
/// relative raises keyed on `(street, depth)`.
pub struct Pluribus;

impl Pluribus {
    /// Row into [`pokerkit::PLURIBUS_INDICES`]. Depth ≥ 2 collapses onto the street's "N" row —
    /// a fourth raise gets the same menu as the third.
    const fn row(street: Street, depth: usize) -> usize {
        let street = match street {
            Street::Pref => 0,
            Street::Flop => 3,
            Street::Turn => 6,
            Street::Rive => 9,
        };
        street + if depth > 2 { 2 } else { depth }
    }

    /// A cell of any table laid out like [`pokerkit::PLURIBUS_INDICES`]: opens at preflop depth
    /// 0, pot-relative rows elsewhere, nothing past the raise cap.
    pub(super) fn indexed(table: &'static [&'static [usize]; 12], street: Street, depth: usize) -> Grid {
        if depth > pokerkit::MAX_RAISE_REPEATS {
            Grid::Raising(&[])
        } else if matches!(street, Street::Pref) && depth == 0 {
            Grid::Opening(&pokerkit::OPENS)
        } else {
            Grid::Raising(table[Self::row(street, depth)])
        }
    }
}

impl Regimen for Pluribus {
    fn grid(&self, street: Street, depth: usize) -> Grid {
        Self::indexed(&pokerkit::PLURIBUS_INDICES, street, depth)
    }

    fn sizing(&self) -> Shape {
        Shape::of([
            ("PLURIBUS_INDICES", format!("{:?}", pokerkit::PLURIBUS_INDICES)),
            ("RAISES", format!("{:?}", pokerkit::RAISES)),
        ])
    }
}
