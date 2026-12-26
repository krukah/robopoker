use crate::mind::Mind;
use kicker::Hindsight;
use kicker::Retrospect;
use parlor::Blueprint;
use parlor::Dirac;
use parlor::Search;
use parlor::VariantExt;
use phh::Oracle;
use pokerkit::Variant;
use std::future::Future;
use std::pin::Pin;

/// Oracle construction by variant: the `--variant` token, and whether to re-solve.
pub(crate) struct Minds(Variant, bool);

impl From<(Variant, bool)> for Minds {
    fn from((variant, solve): (Variant, bool)) -> Self {
        Self(variant, solve)
    }
}

/// Hydrates the blueprint `--lookback` names, then mounts the oracle over it.
impl Retrospect for Minds {
    type Output = Pin<Box<dyn Future<Output = Option<Box<dyn Oracle>>>>>;

    fn retrospect<H>(self) -> Self::Output
    where
        H: Hindsight,
    {
        Box::pin(async move {
            let model = parlor::Players::hydrate::<H>(daybook::Pool::db().await).await;
            Self::mind(self.0, model, self.1)
        })
    }
}

impl Minds {
    /// Looks a bot up by its `--variant` token.
    ///
    /// `solve` chooses which half of the brain answers. [`parlor::Brain::policy`] is the in-memory
    /// blueprint lookup — microseconds. [`parlor::Brain::distrib`] is that plus a fresh subgame CFR re-
    /// solve on any variant that carries one — seconds.
    #[rustfmt::skip]
    fn mind<H>(variant: Variant, model: &'static nlhe::Flagship<H>, solve: bool) -> Option<Box<dyn Oracle>>
    where
        H: Hindsight,
    {
        let tag = variant.tag()?;
        Some(match (tag.config().searches(), tag.config().dirac()) {
            (false, false) => Mind::<             Blueprint<H>  >::boxed(tag, model, solve),
            (false, true ) => Mind::<Dirac<       Blueprint<H> >>::boxed(tag, model, solve),
            (true,  false) => Mind::<      Search<Blueprint<H>> >::boxed(tag, model, solve),
            (true,  true ) => Mind::<Dirac<Search<Blueprint<H>>>>::boxed(tag, model, solve),
        })
    }
}
