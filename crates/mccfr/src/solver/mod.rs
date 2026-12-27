//! The CFR training loop: [`Solver`] orchestrates tree sampling and regret
//! updates over [`TreeBuilder`] trees and [`Decisions`] update vectors.

mod batch;
mod builder;
mod decisions;
mod encounter;
mod grower;
mod shard;
mod solver;
mod spent;
mod tabular;

pub use batch::*;
pub use builder::*;
pub use decisions::*;
pub use encounter::*;
pub use grower::*;
pub use shard::*;
pub use solver::*;
pub use spent::*;
pub use tabular::*;
