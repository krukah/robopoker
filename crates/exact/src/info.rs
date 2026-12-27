use mccfr::*;
use subgame::*;

/// An info set of the same public half, over exact secrets.
pub type ExactInfo<I, Fine> = Composite<PublicOf<I>, Sight<Fine, SecretOf<I>>>;
