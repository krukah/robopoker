use mccfr::*;
use subgame::*;

/// What a solve at grain `G` keys each of a [`Sighted`] source's hands by.
pub type KeyOf<N, G> = <G as Grain>::Key<<N as Sighted>::Fine>;
/// The secret such a solve gives each of them.
pub type SightOf<N, G> = Sight<KeyOf<N, G>, SecretOf<N>>;

/// How finely a solve tells hands apart, as a function on types: what each hand's own `Fine`
/// label becomes in the solve's keys.
pub trait Grain: Send + Sync + 'static {
    type Key<Fine>: Label
    where
        Fine: Label;

    fn key<Fine>(fine: Fine) -> Self::Key<Fine>
    where
        Fine: Label;

    /// `sight`, told apart only this finely.
    fn blur<Fine, Y>(sight: Sight<Fine, Y>) -> Sight<Self::Key<Fine>, Y>
    where
        Fine: Label,
        Y: CfrSecret,
    {
        Sight::new(Self::key(sight.fine()), sight.coarse())
    }
}
