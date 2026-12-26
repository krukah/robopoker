//! Extension trait for discretizing posteriors into belief partitions: sorts secrets by reach
//! and cuts them into W segments of about equal mass. World 0 holds the highest-reach secrets,
//! world W-1 the lowest.
use crate::Belief;
use crate::Placed;
use crate::World;
use mccfr::CfrSecret;
use mccfr::Posterior;
use mccfr::Scored;
use mccfr::units::Probability;

/// Cuts a posterior into W worlds by quantile.
pub trait Partition<Y>
where
    Y: CfrSecret,
{
    fn partition<const W: usize>(self) -> Belief<Y, W>;
}

impl<Y> Partition<Y> for Posterior<Y>
where
    Y: CfrSecret,
{
    /// A secret that spans several segments fills only the one it starts in, so none is skipped.
    fn partition<const W: usize>(self) -> Belief<Y, W> {
        let segment = self.total() / W as Probability;
        let mut ranked = self.into_iter().collect::<Vec<_>>();
        ranked.sort_by(|Scored(_, a), Scored(_, b)| b.total_cmp(a));
        ranked
            .into_iter()
            .scan((0, 0.0), |(index, mass), secret| {
                let world = World::from(*index);
                *mass += secret.1;
                if *mass >= segment * (*index + 1) as Probability {
                    *index = (*index + 1).min(W - 1);
                }
                Some(Placed(world, secret))
            })
            .collect()
    }
}
