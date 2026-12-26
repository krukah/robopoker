use crate::*;
use mccfr::units::Utility;
use mccfr::*;

/// How an encoder values a depth-limited frontier against a blueprint. The default, uniform
/// payoffs at the blueprint's frontier value, ignores which continuation each player picks.
pub trait Frontier<const D: usize>: Encoding {
    /// The secret `turn` holds, whoever is to act.
    fn holding(&self, game: &GameOf<Self>, turn: TurnOf<Self>) -> SecretOf<Self>;

    fn payoff<P, R>(&self, blueprint: &P, at: &Horizon<GameOf<Self>>, picks: Picks, rng: &mut R) -> Utility
    where
        P: Profile<F = Self::F>,
        R: rand::Rng + ?Sized,
    {
        let _ = (picks, rng);
        blueprint.frontier_payoff(&self.encode(at.game(), at.prefix().nearest()))
    }
}
