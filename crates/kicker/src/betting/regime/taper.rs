use super::*;
use deuce::Street;

/// Pluribus through the flop, then two turn sizes and one river size.
pub struct Taper;

impl Regimen for Taper {
    fn grid(&self, street: Street, depth: usize) -> Grid {
        Pluribus::indexed(&pokerkit::TAPER_INDICES, street, depth)
    }

    fn sizing(&self) -> Shape {
        Shape::of([
            ("TAPER_INDICES", format!("{:?}", pokerkit::TAPER_INDICES)),
            ("RAISES", format!("{:?}", pokerkit::RAISES)),
        ])
    }
}
