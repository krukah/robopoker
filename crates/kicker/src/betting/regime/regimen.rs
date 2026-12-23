//! The behavior half of a [`pokerkit::Regime`].
//!
//! `Regime` is the *selector* — a `clap::ValueEnum` parsed from `--regime`, and the suffix on
//! every policy-layer table. `Regimen` is what the selector resolves to: the bet-size menu for
//! each `(street, depth)` cell, and that menu's identity.
use super::*;
use deuce::Street;

/// A bet-sizing abstraction: which raises exist where, and what that makes it.
pub trait Regimen {
    /// The raise menu for one `(street, depth)` cell, or `None` past
    /// [`pokerkit::MAX_RAISE_REPEATS`], where the raise war is over.
    fn grid(&self, street: Street, depth: usize) -> Option<Grid>;

    /// The sizing terms this regime adds to [`Shape::common`] in [`Self::config`].
    fn sizing(&self) -> Shape;

    /// Every constant the tree's shape depends on, regime-specific and shared.
    ///
    /// Two runs agree on a blueprint iff they agree on this, so `fingerprint_<regime>_<version>`
    /// stores it, and the trainer and server compare it on startup.
    fn config(&self) -> Shape {
        Shape::common().chain(self.sizing())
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
        }
    }
}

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
}

impl Regimen for Pluribus {
    fn grid(&self, street: Street, depth: usize) -> Option<Grid> {
        if depth > pokerkit::MAX_RAISE_REPEATS {
            None
        } else if matches!(street, Street::Pref) && depth == 0 {
            Some(Grid::Opening(&pokerkit::OPENS))
        } else {
            Some(Grid::Postflop(pokerkit::PLURIBUS_INDICES[Self::row(street, depth)]))
        }
    }

    fn sizing(&self) -> Shape {
        Shape::of([
            ("PLURIBUS_INDICES", format!("{:?}", pokerkit::PLURIBUS_INDICES)),
            ("RAISES", format!("{:?}", pokerkit::RAISES)),
        ])
    }
}

/// Slumbot-matching menu: half pot and full pot at every cell, which minimizes translation loss
/// against that bot's own tree.
pub struct Slumbot;

impl Regimen for Slumbot {
    fn grid(&self, _: Street, depth: usize) -> Option<Grid> {
        (depth <= pokerkit::MAX_RAISE_REPEATS).then_some(Grid::Postflop(pokerkit::SLUMBOT_INDICES))
    }

    fn sizing(&self) -> Shape {
        Shape::of([
            ("SLUMBOT_INDICES", format!("{:?}", pokerkit::SLUMBOT_INDICES)),
            ("RAISES", format!("{:?}", pokerkit::RAISES)),
        ])
    }
}
