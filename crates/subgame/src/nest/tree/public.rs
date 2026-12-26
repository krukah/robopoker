//! Public state for off-tree-augmented (nested) subgames.
use crate::*;
use mccfr::*;

/// Public-state wrapper. `Entry` is the one decision point whose menu gets the
/// off-tree action appended; `Augmented` sits below it; everywhere else is `Game`.
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub enum NestPublic<X, Off> {
    /// A canonical decision point.
    Game(X),
    /// The nesting entry: canonical menu ∪ `{Off(off)}`.
    Entry(X, Off),
    /// A descendant of the entry: canonical menu, kept apart from `Game`.
    Augmented(X),
}

impl<X, Off> NestPublic<X, Off> {
    pub fn inner(&self) -> X
    where
        X: Copy,
    {
        match self {
            Self::Game(x) | Self::Entry(x, _) | Self::Augmented(x) => *x,
        }
    }

    /// The off-tree action this menu gains.
    pub fn off(&self) -> Option<Off>
    where
        Off: Copy,
    {
        match self {
            Self::Entry(_, off) => Some(*off),
            Self::Game(_) | Self::Augmented(_) => None,
        }
    }

    /// The tag for a node of `game`, one per stage.
    pub fn tag<G>(inner: X, game: &NestGame<G>) -> Self
    where
        G: Augmentable<Off = Off>,
    {
        match game.stage() {
            NestStage::Entry => Self::Entry(inner, game.off()),
            NestStage::Detoured => Self::Augmented(inner),
            NestStage::Declined => Self::Game(inner),
        }
    }
}

impl<X, Off> CfrPublic for NestPublic<X, Off>
where
    X: CfrPublic,
    X::G: Augmentable<Off = Off>,
    Off: OffPayload,
{
    type G = NestGame<X::G>;

    fn menu(&self) -> impl Iterator<Item = MenuOf<Self>> + use<X, Off> {
        self.inner()
            .menu()
            .map(NestEdge::Game)
            .chain(self.off().map(NestEdge::Off))
    }

    fn count(&self) -> usize {
        self.inner().count() + self.off().iter().count()
    }

    fn observed(&self) -> Option<MenuOf<Self>> {
        self.off().map(NestEdge::Off)
    }
}
