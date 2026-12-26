//! NLHE public state: the betting the key remembers + available choices.
use super::*;
use kicker::*;
use mccfr::*;

/// NLHE public state: the [`Hindsight`] `H` the key keeps of the betting (the current street,
/// and as much before it as `H` reads), the available choices, and `field`, the button-anchored
/// live set and acting position. `field` carries no information at N=2 but distinguishes
/// multiway spots at N>2.
///
/// Street is not stored here; it is embedded in [`NlheSecret`]'s encoding.
#[derive(Debug, Default, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct NlhePublic<H = Myopic> {
    hindsight: H,
    choices: Path,
    field: Field,
}

impl NlhePublic {
    pub fn new(subgame: Subgame, choices: Path, field: Field) -> Self {
        Self::remember(Myopic::from(subgame), choices, field)
    }
}

impl<H> NlhePublic<H>
where
    H: Hindsight,
{
    pub fn remember(hindsight: H, choices: Path, field: Field) -> Self {
        Self {
            hindsight,
            choices,
            field,
        }
    }

    /// The public half at `game`, given the path's edges nearest first.
    pub fn at<P>(game: &NlheGame, past: P) -> Self
    where
        P: IntoIterator<Item = NlheEdge>,
    {
        let hindsight = H::recall(game.as_ref().banked(), past.into_iter().map(Edge::from));
        Self::remember(hindsight, game.as_ref().choices(hindsight.subgame().aggression()), game.field())
    }

    /// The public half at a live hand.
    pub fn recalled<R>(recall: &R) -> Self
    where
        R: Recall,
    {
        let history = recall.history();
        let head = recall.retold(history.last().copied());
        let hindsight = H::recall(head.banked(), history.into_iter().rev());
        Self::remember(hindsight, head.choices(hindsight.subgame().aggression()), head.field())
    }

    /// What the key keeps of the betting.
    pub fn hindsight(&self) -> H {
        self.hindsight
    }

    /// Current-street historical edges as a Path.
    pub fn subgame(&self) -> Subgame {
        self.hindsight.subgame()
    }

    /// Aggression (trailing aggressive actions) for bet sizing grid selection.
    pub fn aggression(&self) -> usize {
        self.subgame().aggression()
    }

    /// Button-anchored live set + acting position.
    pub fn field(&self) -> Field {
        self.field
    }

    /// The available choices, packed.
    fn options(&self) -> Path {
        self.choices
    }
}

impl<H> CfrPublic for NlhePublic<H>
where
    H: Hindsight,
{
    type G = NlheGame;

    fn menu(&self) -> impl Iterator<Item = NlheEdge> + use<H> {
        self.options().into_iter().map(NlheEdge::from)
    }

    fn count(&self) -> usize {
        self.options().length()
    }
}
