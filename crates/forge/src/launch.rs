use crate::*;
use kicker::Hindsight;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use tokio_postgres::Client;

/// A database about to fast-train the blueprint `--lookback` names.
pub struct Launch(Arc<Client>);

impl From<Arc<Client>> for Launch {
    fn from(client: Arc<Client>) -> Self {
        Self(client)
    }
}

impl kicker::Retrospect for Launch {
    type Output = Pin<Box<dyn Future<Output = ()> + Send>>;

    fn retrospect<H>(self) -> Self::Output
    where
        H: Hindsight,
    {
        Box::pin(async move { Box::pin(FastSession::<H>::new(self.0)).await.train().await })
    }
}
