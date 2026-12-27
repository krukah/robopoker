use mccfr::*;

/// A state, beside the one a blueprint should be told of where they differ: the same hand with an
/// action it knows in place of one it does not, so that its menus are ones the blueprint trained on.
///
/// The two are stepped alike, and part for good once it is someone else's turn in one of them.
#[derive(Debug, Clone, Copy)]
pub struct Twin<G>
where
    G: CfrGame,
{
    real: G,
    told: Option<G>,
}

impl<G> From<G> for Twin<G>
where
    G: CfrGame,
{
    fn from(real: G) -> Self {
        Self { real, told: None }
    }
}

impl<G> Twin<G>
where
    G: CfrGame,
{
    pub fn new(real: G, told: Option<G>) -> Self {
        Self {
            told: told.filter(|told| told.turn() == real.turn()),
            real,
        }
    }

    pub fn real(&self) -> &G {
        &self.real
    }

    /// The state to look up.
    pub fn told(&self) -> &G {
        self.retold().unwrap_or(self.real())
    }

    /// The state to look up, if it is another than the real one.
    pub fn retold(&self) -> Option<&G> {
        self.told.as_ref()
    }

    #[must_use]
    pub fn apply(&self, edge: G::E) -> Self {
        self.map(|game| game.apply(edge))
    }

    #[must_use]
    pub fn map<F>(&self, f: F) -> Self
    where
        F: Fn(&G) -> G,
    {
        Self::new(f(self.real()), self.retold().map(f))
    }

    /// `None` if the real state maps to nothing.
    pub fn try_map<F>(&self, f: F) -> Option<Self>
    where
        F: Fn(&G) -> Option<G>,
    {
        f(self.real()).map(|real| Self::new(real, self.retold().and_then(f)))
    }
}
