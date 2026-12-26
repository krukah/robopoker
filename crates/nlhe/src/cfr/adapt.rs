//! [`Adapt`] — a subgame sampler generalized over its blueprint store.
//!
//! [`Flagship`] hard-codes `Blueprint = Book<NlheInfo>`, the whole strategy table in RAM. [`Adapt`]
//! offers the same `adapt_full` surface over any `B` readable
//! through [`Profile`] + [`Clock`] — [`LazyBlueprint`] for DB-backed RAM-free play
//! (aliased [`Lazy`]), or [`Book<NlheInfo>`] moved in.
use super::*;
use kicker::*;
use mccfr::*;
use pokerkit::*;
use subgame::*;

/// A subgame sampler bundling a borrowed encoder with an owned blueprint `B`.
///
/// Encoding delegates to the [`NlheEncoder`]; strategy lookups go through `B`.
/// Instantiate `B` with [`LazyBlueprint`] for RAM-free play or [`Book<NlheInfo>`]
/// for the in-memory table.
pub struct Adapt<'encoder, B, H = Myopic> {
    encoder: &'encoder NlheEncoder<H>,
    blueprint: B,
}

/// The DB-backed instantiation: a subgame sampler that never loads the
/// blueprint into RAM.
pub type Lazy<'encoder, H = Myopic> = Adapt<'encoder, LazyBlueprint<H>, H>;

impl<'encoder, B, H> Adapt<'encoder, B, H> {
    pub fn new(encoder: &'encoder NlheEncoder<H>, blueprint: B) -> Self {
        Self { encoder, blueprint }
    }

    pub fn encoder(&self) -> &'encoder NlheEncoder<H> {
        self.encoder
    }

    pub fn blueprint(&self) -> &B {
        &self.blueprint
    }
}

impl<H> Adapt<'_, LazyBlueprint<H>, H>
where
    H: Hindsight,
{
    /// Distinct blueprint infos pulled from the store this session — the
    /// realized working-set size, versus the whole table under [`Flagship`].
    pub fn fetches(&self) -> usize {
        self.blueprint().fetches()
    }
}

impl<B, H> CfrSpec for Adapt<'_, B, H>
where
    H: Hindsight,
{
    type F = NlheInfo<H>;
}

impl<B, H> Encoding for Adapt<'_, B, H>
where
    H: Hindsight,
{
    fn public<P>(&self, game: &GameOf<Self>, past: P) -> PublicOf<Self>
    where
        P: IntoIterator<Item = EdgeOf<Self>>,
    {
        self.encoder().public(game, past)
    }

    fn secret(&self, game: &GameOf<Self>) -> SecretOf<Self> {
        self.encoder().secret(game)
    }
}

impl<B, H> DepthSampler<{ pokerkit::FRONTIER_LEAVES }> for Adapt<'_, B, H>
where
    B: Profile<F = NlheInfo<H>>,
    H: Hindsight,
{
    type Blueprint = B;

    fn blueprint(&self) -> &Self::Blueprint {
        &self.blueprint
    }

    fn holding(&self, game: &GameOf<Self>, turn: TurnOf<Self>) -> SecretOf<Self> {
        self.encoder().holding(game, turn)
    }

    fn payoff<R>(&self, at: &Horizon<GameOf<Self>>, picks: Picks, rng: &mut R) -> Utility
    where
        R: rand::Rng + ?Sized,
    {
        self.encoder().payoff(self.blueprint(), at, picks, rng)
    }
}

impl<B, H> Redeal for Adapt<'_, B, H>
where
    H: Hindsight,
{
    const REDRAWS: usize = NlheEncoder::<H>::REDRAWS;

    fn redeal<R>(&self, game: &GameOf<Self>, deal: DealOf<Self>, rng: &mut R) -> Option<GameOf<Self>>
    where
        R: rand::Rng + ?Sized,
    {
        self.encoder().redeal(game, deal, rng)
    }
}

impl<B, H> Adapt<'_, B, H>
where
    B: Clock<F = NlheInfo<H>> + Sync,
    H: Hindsight,
{
    /// Combined safe + depth-limited solve. Parallels [`NlheSolver::adapt_full`].
    pub fn adapt_full(
        &self,
        recall: &Witness,
    ) -> SubGameSolver<'_, { pokerkit::N_WORLDS }, { pokerkit::FRONTIER_LEAVES }, Self> {
        SubGameSolver::new(
            self,
            self.holder(recall, NlheTurn::narrator(recall)),
            self.holder(recall, NlheTurn::opponent(recall)),
            NlheGrid::recall(recall),
        )
    }

    /// `turn`, with the range the blueprint gives it along `recall`.
    fn holder(&self, recall: &Witness, turn: NlheTurn) -> HolderOf<Self, { pokerkit::N_WORLDS }> {
        Holder::new(turn, self.encoder().posterior(self.blueprint(), recall, turn).partition())
    }
}
