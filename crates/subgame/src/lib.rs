//! Real-time subgame solving, assembled from parts that know nothing of each other.
//!
//! A [`Source`] is what a solve is built over. [`Trained`] is the base one, a blueprint and its
//! encoder. The `nesting` crate wraps one to add off-tree actions, and `exact` wraps one to deal
//! concrete hands. [`SubgameSolver`] takes the finished stack and solves it down to a [`Horizon`].

mod deal;
mod depth;
mod hands;
pub use deal::*;
pub use depth::*;
pub use hands::*;

mod entry;
mod frozen;
mod harvested;
mod hyperparams;
mod lens;
mod overlay;
mod reaped;
mod seed;
mod solver;
mod source;
mod trained;
mod twin;
mod view;

pub use entry::*;
pub use frozen::*;
pub use harvested::*;
pub use hyperparams::*;
pub use lens::*;
pub use overlay::*;
pub use reaped::*;
pub use seed::*;
pub use solver::*;
pub use source::*;
pub use trained::*;
pub use twin::*;
pub use view::*;
