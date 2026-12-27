#![doc = include_str!("doc/players.md")]

/// Helpers shared across the players module.
pub struct Players;

impl Players {
    /// Hydrate a [`Flagship`](nlhe::Flagship) blueprint from the database and leak
    /// it as `'static`, for an [`Agent`](crate::Agent) to play from.
    ///
    /// The only DB-bound path — every bot reads the in-memory blueprint, so
    /// there are no per-decision roundtrips. Call once per process and share the
    /// reference across all bots / spawned variant tasks.
    #[cfg(feature = "server")]
    pub async fn hydrate<H>(client: std::sync::Arc<tokio_postgres::Client>) -> &'static nlhe::Flagship<H>
    where
        H: kicker::Hindsight,
    {
        Box::leak(Box::new(nlhe::NlheBlueprint::solver(client).await))
    }

    /// [`Self::hydrate`] under the key type `--lookback` names.
    #[cfg(feature = "server")]
    pub async fn hydrate_blueprint(client: std::sync::Arc<tokio_postgres::Client>) -> &'static dyn crate::Model {
        kicker::Retrospect::active(crate::Hydration::from(client)).await
    }
}
