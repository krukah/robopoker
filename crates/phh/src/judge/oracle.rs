//! The one question this crate asks a strategy, and the shape of an answer.
//!
//! [`Oracle`] is the smallest surface both consumers need. Tier 2 ([`crate::Agreement`]) asks
//! once per logged decision; Tier 3 ([`crate::Ledger`]) asks thousands of times inside a
//! rollout.

use super::*;
use kicker::*;

/// A strategy that can be asked what it would do at an information set.
///
/// One method, deliberately synchronous: a rollout makes thousands of these
/// calls in sequence, so anything with a round trip in it is the wrong shape.
/// Point it at an in-memory blueprint.
pub trait Oracle {
    /// Edge weights at `witness`. An empty [`Policy`] means the strategy has
    /// never been to this information set — callers decide what that costs.
    fn policy(&self, witness: &Witness) -> Policy;
}

impl<O> Oracle for &O
where
    O: Oracle + ?Sized,
{
    fn policy(&self, witness: &Witness) -> Policy {
        (**self).policy(witness)
    }
}

impl<O> Oracle for Box<O>
where
    O: Oracle + ?Sized,
{
    fn policy(&self, witness: &Witness) -> Policy {
        (**self).policy(witness)
    }
}

impl<O> Oracle for std::sync::Arc<O>
where
    O: Oracle + ?Sized,
{
    fn policy(&self, witness: &Witness) -> Policy {
        (**self).policy(witness)
    }
}
