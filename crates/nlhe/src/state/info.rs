use super::*;
use deuce::*;
use kicker::*;
use mccfr::*;
use pokerkit::Arbitrary;

/// NLHE information set: public state (current-street edges + choices) paired with an
/// abstraction bucket. Training recall is `Perfect` and inference recall is `Witness`, but CFR
/// indexes both by this same key.
#[derive(Debug, Default, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct NlheInfo(Composite<NlhePublic, NlheSecret>);

impl NlheInfo {
    fn new(public: NlhePublic, secret: NlheSecret) -> Self {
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

impl std::fmt::Display for NlheInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}>>{}", self.street(), self.subgame(), self.bucket())
    }
}

impl CfrInfo for NlheInfo {
    type X = NlhePublic;
    type Y = NlheSecret;

    fn public(&self) -> Self::X {
        self.0.public()
    }

    fn secret(&self) -> Self::Y {
        self.0.secret()
    }

    fn join(public: NlhePublic, secret: NlheSecret) -> Self {
        Self::new(public, secret)
    }
}

impl<R> From<(&R, Abstraction)> for NlheInfo
where
    R: Recall,
{
    /// Info set for policy lookup, with `choices()` taken from the live recall state
    /// (`recall.head()`).
    ///
    /// An earlier design replayed the recall's edges through `CfrGame::apply` and used the
    /// canonical state, so snapped chip amounts would match the trained infosets even for off-
    /// grid recall actions.
    fn from((recall, secret): (&R, Abstraction)) -> Self {
        let head = recall.head();
        let subgame = recall.subgame();
        let choices = head.choices(subgame.aggression());
        Self::from((subgame, secret, choices, head.field()))
    }
}

impl From<(Subgame, Abstraction, Path, Field)> for NlheInfo {
    fn from((subgame, secret, choices, field): (Subgame, Abstraction, Path, Field)) -> Self {
        let subgame = subgame
            .into_iter()
            .rev()
            .take_while(kicker::Edge::is_choice)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<Subgame>();
        let public = NlhePublic::new(subgame, choices, field);
        let secret = NlheSecret::from(secret);
        Self::new(public, secret)
    }
}

impl Arbitrary for NlheInfo {
    fn random() -> Self {
        use rand::prelude::IndexedRandom;
        use std::ops::Not;
        loop {
            let street = Street::random();
            let (mut game, mut depth) = (Game::root(), 0usize);
            let subgame = std::iter::from_fn(|| {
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
            .filter(kicker::Edge::is_choice)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .take_while(kicker::Edge::is_choice)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<Subgame>();
            let choices = game.choices(subgame.aggression());
            if choices.length() > 0 {
                let secret = NlheSecret::from(Abstraction::from(street));
                return Self::new(NlhePublic::new(subgame, choices, game.field()), secret);
            }
        }
    }
}
