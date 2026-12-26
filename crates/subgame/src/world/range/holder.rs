use crate::*;
use mccfr::*;

/// A player, and what the other side believes it holds.
#[derive(Debug, Clone)]
pub struct Holder<T, Y, const W: usize>
where
    T: CfrTurn,
    Y: CfrSecret,
{
    turn: T,
    belief: Belief<Y, W>,
}

/// A [`Holder`] in the game a spec names.
pub type HolderOf<N, const W: usize> = Holder<TurnOf<N>, SecretOf<N>, W>;

impl<T, Y, const W: usize> Holder<T, Y, W>
where
    T: CfrTurn,
    Y: CfrSecret,
{
    pub fn new(turn: T, belief: Belief<Y, W>) -> Self {
        Self { turn, belief }
    }

    pub fn turn(&self) -> T {
        self.turn
    }

    pub fn belief(&self) -> &Belief<Y, W> {
        &self.belief
    }

    /// See [`Belief::sample`].
    pub fn sample<R>(&self, rng: &mut R) -> World
    where
        R: rand::Rng + ?Sized,
    {
        self.belief().sample(rng)
    }

    /// This player's range, narrowed to one world of it.
    pub fn stratum(&self, world: World) -> Stratum<'_, T, Y, W> {
        Stratum::new(self, world)
    }
}
