use crate::*;
use mccfr::*;

/// A nested info set: the inner public half as it is and as the blueprint is told it, the inner
/// secret unchanged.
pub type NestInfo<I, Off> = Composite<NestPublic<PublicOf<I>, Off>, SecretOf<I>>;
