use super::*;
use deuce::*;
use kicker::*;
use mccfr::*;
use pokerkit::Arbitrary;

/// NLHE information set: public state (the [`Hindsight`] `H` of the betting, choices) paired
/// with an abstraction bucket. Training recall is `Perfect` and
/// inference recall is `Witness`, but CFR indexes both by this same key.
#[derive(Debug, Default, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct NlheInfo<H = Myopic>(Composite<NlhePublic<H>, NlheSecret>);

impl<H> NlheInfo<H>
where
    H: Hindsight,
{
    pub(crate) fn new(public: NlhePublic<H>, secret: NlheSecret) -> Self {
        Self(Composite::new(public, secret))
    }

    /// The current street (from secret's embedded street).
    pub fn street(&self) -> Street {
        self.0.secret().street()
    }

    /// Depth (trailing aggressive actions) for bet sizing grid selection.
    pub fn aggression(&self) -> usize {
        self.0.public().aggression()
    }

    /// Current-street historical edges as a Path.
    pub fn subgame(&self) -> Subgame {
        self.0.public().subgame()
    }

    /// What the key keeps of the betting.
    pub fn hindsight(&self) -> H {
        self.0.public().hindsight()
    }

    /// Available actions at this decision point.
    pub fn choices(&self) -> Path {
        CfrPublic::menu(&self.0.public()).map(Edge::from).collect()
    }

    /// The private abstraction bucket.
    pub fn bucket(&self) -> NlheSecret {
        self.0.secret()
    }

    /// Button-anchored live set + acting position.
    pub fn field(&self) -> Field {
        self.0.public().field()
    }
}

impl<H> std::fmt::Display for NlheInfo<H>
where
    H: Hindsight,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}>>{}", self.street(), self.hindsight(), self.bucket())
    }
}

impl<H> CfrInfo for NlheInfo<H>
where
    H: Hindsight,
{
    type X = NlhePublic<H>;
    type Y = NlheSecret;

    fn public(&self) -> Self::X {
        self.0.public()
    }

    fn secret(&self) -> Self::Y {
        self.0.secret()
    }

    fn join(public: NlhePublic<H>, secret: NlheSecret) -> Self {
        Self::new(public, secret)
    }
}

impl<R, H> From<(&R, Abstraction)> for NlheInfo<H>
where
    R: Recall,
    H: Hindsight,
{
    /// Info set for policy lookup, with `choices()` taken from the live recall state
    /// (`recall.head()`).
    ///
    /// An earlier design replayed the recall's edges through `CfrGame::apply` and used the
    /// canonical state, so snapped chip amounts would match the trained infosets even for off-
    /// grid recall actions.
    fn from((recall, secret): (&R, Abstraction)) -> Self {
        Self::new(NlhePublic::recalled(recall), NlheSecret::from(secret))
    }
}

/// Keeps only the subgame's trailing choice edges.
impl From<(Subgame, Abstraction, Path, Field)> for NlheInfo {
    fn from((subgame, secret, choices, field): (Subgame, Abstraction, Path, Field)) -> Self {
        Self::from((Myopic::recall(0, subgame.rev()), secret, choices, field))
    }
}

/// A stored row's key.
impl<H> From<(H, Abstraction, Path, Field)> for NlheInfo<H>
where
    H: Hindsight,
{
    fn from((hindsight, secret, choices, field): (H, Abstraction, Path, Field)) -> Self {
        Self::new(NlhePublic::remember(hindsight, choices, field), NlheSecret::from(secret))
    }
}

impl Arbitrary for NlheInfo {
    fn random() -> Self {
        use rand::prelude::IndexedRandom;
        use std::ops::Not;
        loop {
            let street = Street::random();
            let (mut game, mut depth) = (Game::root(), 0usize);
            let past = std::iter::from_fn(|| {
                (game.street() < street || game.turn().is_chance()).then(|| {
                    game.choices(depth)
                        .into_iter()
                        .filter(|e| !e.is_folded())
                        .collect::<Vec<_>>()
                        .choose(&mut rand::rng())
                        .map(|&e| {
                            let a = if e.is_chance() { game.reveal(&mut rand::rng()) } else { game.actionize(e) };
                            game = game.apply(game.snap(a));
                            depth = e
                                .is_chance()
                                .not()
                                .then(|| depth + usize::from(e.is_aggro()))
                                .unwrap_or(0);
                            e
                        })
                })?
            })
            .collect::<Vec<_>>();
            let public = NlhePublic::<Myopic>::at(&NlheGame::from(game), past.into_iter().rev().map(NlheEdge::from));
            if public.count() > 0 {
                return Self::new(public, NlheSecret::from(Abstraction::from(street)));
            }
        }
    }
}
