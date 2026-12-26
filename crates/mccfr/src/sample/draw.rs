use crate::Scored;
use crate::units::Probability;
use rand::distr::Distribution;
use rand::distr::Uniform;

impl<I, T> Draw<T> for I where I: Iterator<Item = Scored<T>> + Clone {}

/// Draws from scored items in proportion to their scores. The iterator is read twice, for the
/// total and then for the item, where `rand`'s own weighted draws collect the running sums.
pub trait Draw<T>: Iterator<Item = Scored<T>> + Clone {
    /// `None` if the scores sum to nothing.
    fn draw<R>(self, rng: &mut R) -> Option<T>
    where
        R: rand::Rng + ?Sized,
    {
        let total = self.clone().map(|Scored(_, score)| score).sum::<Probability>();
        let mark = Uniform::new(0.0, total).ok()?.sample(rng);
        self.clone()
            .scan(0.0, |sum, Scored(item, score)| {
                *sum += score;
                Some(Scored(item, *sum))
            })
            .find(|Scored(_, sum)| *sum > mark)
            .or_else(|| self.last())
            .map(|Scored(item, _)| item)
    }
}
