//! The numbers CFR runs on.
//!
//! Named by path rather than re-exported at the crate root, since a game's own vocabulary often
//! has a `Utility` or a `Probability` too.

mod accrual;
mod energy;
mod entropy;
mod epsilon;
mod mass;
mod probability;
mod utility;

pub use accrual::*;
pub use energy::*;
pub use entropy::*;
pub use epsilon::*;
pub use mass::*;
pub use probability::*;
pub use utility::*;
