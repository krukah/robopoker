use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use kicker::*;
use tokio_postgres::Client;

use super::Model;

/// A database about to yield the blueprint `--lookback` names, as a [`Model`].
pub struct Hydration(Arc<Client>);

impl From<Arc<Client>> for Hydration {
    fn from(client: Arc<Client>) -> Self {
        Self(client)
    }
}

impl Retrospect for Hydration {
    type Output = Pin<Box<dyn Future<Output = &'static dyn Model> + Send>>;

    fn retrospect<H>(self) -> Self::Output
    where
        H: Hindsight,
    {
        Box::pin(async move { super::Players::hydrate::<H>(self.0).await as &'static dyn Model })
    }
}
