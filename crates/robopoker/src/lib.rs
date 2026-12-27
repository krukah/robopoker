//! Poker solver toolkit for game-theoretically optimal strategies.
//!
//! Re-exports the published library crates under stable aliases. The auth, game-hosting,
//! server, and training-orchestration crates live in the workspace but are not published;
//! depend on the repository directly to use them.

/// PostgreSQL bulk-IO pipeline.
pub use daybook as database;
/// Card primitives and hand evaluation.
pub use deuce as cards;
/// Concrete hands for a subgame solve, each dealt by its own reach.
pub use exact;
/// Poker game engine.
pub use kicker as gameplay;
/// Local best response.
pub use lbr;
/// Hierarchical k-means abstraction (EMD).
pub use lloyd as clustering;
/// Game-agnostic CFR framework.
pub use mccfr;
/// Optimal transport (Sinkhorn, EMD).
pub use monge as transport;
/// Off-tree actions inside a subgame solve.
pub use nesting;
/// No-Limit Hold'em solver.
pub use nlhe as holdem;
/// Type aliases, constants, shared traits.
pub use pokerkit as core;
/// Depth-limited subgame solving.
pub use subgame;

// Re-export commonly used types at the root
pub use pokerkit::*;
