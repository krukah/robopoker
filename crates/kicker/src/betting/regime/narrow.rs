use super::*;
use deuce::Street;

/// Pluribus preflop, then at most two sizes on the flop and turn and one on the river.
pub struct Narrow;

impl Regimen for Narrow {
    fn grid(&self, street: Street, depth: usize) -> Grid {
        Pluribus::indexed(&pokerkit::NARROW_INDICES, street, depth)
    }

    fn sizing(&self) -> Shape {
        Shape::of([
            ("NARROW_INDICES", format!("{:?}", pokerkit::NARROW_INDICES)),
            ("RAISES", format!("{:?}", pokerkit::RAISES)),
        ])
    }
}
