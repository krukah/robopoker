use crate::*;
use mccfr::*;

/// The inner public half of the real state, whose menu is played, and of the one a blueprint is
/// `told` of where it differs. The `strays` before it tell apart an off-tree action and its stand-in,
/// which may leave the same menus.
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct NestPublic<X, Off> {
    offer: Option<Off>,
    strays: usize,
    real: X,
    told: Option<X>,
}

impl<X, Off> NestPublic<X, Off>
where
    X: Copy + PartialEq,
    Off: Copy,
{
    pub fn new(offer: Option<Off>, strays: usize, real: X, told: Option<X>) -> Self {
        Self {
            told: told.filter(|told| *told != real),
            offer,
            strays,
            real,
        }
    }

    pub fn real(&self) -> X {
        self.real
    }

    pub fn told(&self) -> X {
        self.retold().unwrap_or(self.real())
    }

    fn retold(&self) -> Option<X> {
        self.told
    }

    /// The off-tree action on the menu here.
    fn offer(&self) -> Option<Off> {
        self.offer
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
        let taken = self.offer().filter(|off| <X::G>::near(*off)).map(<X::G>::standin);
        self.real()
            .menu()
            .filter(move |edge| Some(*edge) != taken)
            .map(NestEdge::Game)
            .chain(self.offer().map(NestEdge::Off))
    }

    fn count(&self) -> usize {
        self.menu().count()
    }
}
