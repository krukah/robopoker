use super::*;
use deuce::Street;

/// Slumbot-matching menu: half pot and full pot at every cell, which minimizes translation loss
/// against that bot's own tree.
pub struct Slumbot;

impl Regimen for Slumbot {
    fn grid(&self, _: Street, depth: usize) -> Grid {
        if depth > pokerkit::MAX_RAISE_REPEATS {
            Grid::Raising(&[])
        } else {
            Grid::Raising(pokerkit::SLUMBOT_INDICES)
        }
    }

    fn sizing(&self) -> Shape {
        Shape::of([
            ("SLUMBOT_INDICES", format!("{:?}", pokerkit::SLUMBOT_INDICES)),
            ("RAISES", format!("{:?}", pokerkit::RAISES)),
        ])
    }
}
