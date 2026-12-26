//! Lossless dealing for the round in play.
//!
//! [`Exact`] deals a source's own hands, each by its own reach, where a bucket could only be hit by
//! rejection. A [`Grain`] then says whether the solve learns per hand or per bucket; the
//! blueprint is read at the bucket either way.

mod by_bucket;
mod by_hand;
mod grain;
mod holdings;
mod label;
mod lens;
mod profile;
mod sight;
mod sighted;
mod sights;
mod source;

pub use by_bucket::*;
pub use by_hand::*;
pub use grain::*;
pub use holdings::*;
pub use label::*;
pub use lens::*;
pub use profile::*;
pub use sight::*;
pub use sighted::*;
pub use sights::*;
pub use source::*;
