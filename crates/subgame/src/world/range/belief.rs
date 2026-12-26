use crate::Placed;
use crate::World;
use mccfr::CfrSecret;
use mccfr::Draw;
use mccfr::Posterior;
use mccfr::Scored;
use rand::Rng;

/// A posterior cut into worlds: each secret is in exactly one, with the reach it had. Produced by
/// [`Partition::partition`](crate::Partition::partition).
#[derive(Debug, Clone)]
pub struct Belief<Y, const W: usize>([Posterior<Y>; W])
where
    Y: CfrSecret;

impl<Y, const W: usize> Belief<Y, W>
where
    Y: CfrSecret,
{
    /// Which world does this secret belong to?
    pub fn world(&self, secret: &Y) -> Option<World> {
        World::all::<W>().find(|world| self.within(*world).contains(secret))
    }

    /// Draws a world in proportion to its mass, or evenly if none has any.
    pub fn sample<R>(&self, rng: &mut R) -> World
    where
        R: Rng + ?Sized,
    {
        World::all::<W>()
            .map(|world| Scored(world, self.within(world).total()))
            .draw(rng)
            .unwrap_or_else(|| World::from(rng.random_range(0..W)))
    }

    /// Draws a secret from `world` in proportion to its reach, or `None` if the world holds no
    /// mass. A secret's reach already sums over its hands, so deal uniformly among them.
    pub fn draw<R>(&self, world: World, rng: &mut R) -> Option<Y>
    where
        R: Rng + ?Sized,
    {
        self.within(world).iter().draw(rng)
    }

    fn within(&self, world: World) -> &Posterior<Y> {
        &self.0[world.index()]
    }
}

impl<Y, const W: usize> FromIterator<Placed<Y>> for Belief<Y, W>
where
    Y: CfrSecret,
{
    fn from_iter<I>(members: I) -> Self
    where
        I: IntoIterator<Item = Placed<Y>>,
    {
        let mut worlds = std::array::from_fn(|_| Posterior::default());
        members
            .into_iter()
            .for_each(|Placed(world, Scored(secret, reach))| worlds[world.index()].accumulate(secret, reach));
        Self(worlds)
    }
}
