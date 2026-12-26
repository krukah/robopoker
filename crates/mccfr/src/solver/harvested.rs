use crate::Reaped;
use crate::units::*;

/// What a solve learned about each edge of the harvested info set, pooled over the info sets it
/// kept that decision under.
#[derive(Debug, Clone)]
pub struct Harvested<E>(smallvec::SmallVec<[Reaped<E>; 8]>);

impl<E> Harvested<E>
where
    E: Copy,
{
    pub fn iter(&self) -> impl Iterator<Item = &Reaped<E>> {
        self.0.iter()
    }

    /// `Σ max(0, R)` over the edges. Divide by the summed visits for regret per iteration.
    pub fn regret(&self) -> Utility {
        self.iter().map(Reaped::regret).sum::<Accrual>() as Utility
    }
}

impl<E> FromIterator<Reaped<E>> for Harvested<E>
where
    E: Copy + PartialEq,
{
    fn from_iter<I>(reaped: I) -> Self
    where
        I: IntoIterator<Item = Reaped<E>>,
    {
        Self(
            reaped
                .into_iter()
                .fold(smallvec::SmallVec::new(), |mut pooled, reaped| {
                    match pooled.iter_mut().find(|other| other.edge() == reaped.edge()) {
                        Some(other) => *other = *other + reaped,
                        None => pooled.push(reaped),
                    }
                    pooled
                }),
        )
    }
}
