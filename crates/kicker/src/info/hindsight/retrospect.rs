use super::*;
use pokerkit::*;

/// A computation generic over the key's [`Hindsight`]. [`Self::active`] is the one place a
/// runtime `--lookback` becomes a key type.
pub trait Retrospect: Sized {
    type Output;

    fn retrospect<H>(self) -> Self::Output
    where
        H: Hindsight;

    fn active(self) -> Self::Output {
        match Lookback::current() {
            Lookback::Street => self.retrospect::<Myopic>(),
            Lookback::Initiative => self.retrospect::<Initiative>(),
            Lookback::Summary => self.retrospect::<Gist>(),
            Lookback::Full => self.retrospect::<Verbatim>(),
        }
    }
}
