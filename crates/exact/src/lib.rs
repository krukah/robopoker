//! Lossless hands for a subgame solve.
//!
//! [`Exact`] deals a source's own hands, each by its own reach, where a bucket could only be hit by
//! rejection. A [`Grain`] then says whether the solve learns per hand or per bucket; the
//! blueprint is read at the bucket either way.

mod by_bucket;
mod by_hand;
mod grain;
mod holdings;
mod info;
mod lens;
mod sights;
mod source;

pub use by_bucket::*;
pub use by_hand::*;
pub use grain::*;
pub use holdings::*;
pub use info::*;
pub use lens::*;
pub use sights::*;
pub use source::*;
