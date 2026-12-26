use super::*;
use kicker::*;

/// A live hand awaiting its key under the active lookback: [`Past::recalled`] retrospects it.
pub struct Recollection<'recall, R>(&'recall R);

impl<'recall, R> From<&'recall R> for Recollection<'recall, R> {
    fn from(recall: &'recall R) -> Self {
        Self(recall)
    }
}

impl<R> Retrospect for Recollection<'_, R>
where
    R: Recall,
{
    type Output = Past;

    fn retrospect<H>(self) -> Past
    where
        H: Hindsight,
    {
        Past::from(NlhePublic::<H>::recalled(self.0).hindsight())
    }
}
