//! The behavior half of a [`pokerkit::Regime`]: the bet-size menu per `(street, depth)` cell,
//! and that menu's identity.
use super::*;
use deuce::Street;

/// A bet-sizing abstraction: which raises exist where, and what that makes it.
pub trait Regimen {
    /// The raise menu for one `(street, depth)` cell, empty past
    /// [`pokerkit::MAX_RAISE_REPEATS`], where the raise war is over.
    fn grid(&self, street: Street, depth: usize) -> Grid;

    /// The sizing terms this regime contributes to the game tree's shape.
    fn sizing(&self) -> Shape;

    /// Every constant the tree's shape depends on, regime-specific and shared.
    ///
    /// Two runs agree on a blueprint iff they agree on this, so `fingerprint_<regime>_<version>`
    /// stores it, and the trainer and server compare it on startup.
    fn config(&self) -> Shape {
        Shape::common().chain(self.sizing()).chain(Shape::lookback())
    }

    /// This regime's game tree, condensed, to tag scoreboard rows.
    fn digest(&self) -> Digest {
        self.config().digest()
    }
}

impl dyn Regimen {
    /// The active regime's behavior, resolved from the process-global selector. The one place
    /// the enum maps to an implementation.
    pub fn active() -> &'static Self {
        match pokerkit::Regime::current() {
            pokerkit::Regime::Pluribus => &Pluribus,
            pokerkit::Regime::Slumbot => &Slumbot,
            pokerkit::Regime::Taper => &Taper,
            pokerkit::Regime::Narrow => &Narrow,
        }
    }
}
