use super::*;

// GAME TREE PARAMETERS
#[cfg(not(feature = "sixmax"))]
pub const N: usize = 2;

#[cfg(feature = "sixmax")]
pub const N: usize = 6;

pub const STACK: Chips = 200;

pub const B_BLIND: Chips = 2;

pub const S_BLIND: Chips = 1;

pub const MAX_RAISE_REPEATS: usize = 3;

/// How far a raise may be from a grid size and still count as it, as a share of the size or of the
/// pot, whichever is larger. Chips are coarse, and a bet this close is not worth a tree of its own.
pub const GRID_TOLERANCE: f64 = 0.05;

/// Words in a subgame-carrying `Path<W>`: 1 heads-up (a `BIGINT` column), 4 multiway, where a legal street can exceed 12 edges.
pub const WORDS: usize = if N > 2 { 4 } else { 1 };

/// Words in a `Verbatim` hindsight: three earlier streets of `WORDS` each, plus one for `Draw`s.
pub const HINDSIGHT_WORDS: usize = 3 * WORDS + 1;

/// Maximum edges in one packed Path word (12 edges × 5 bits = 60 ≤ 64 bits).
pub const MAX_PATH_EDGES: usize = 12;

// BET SIZING ABSTRACTION RAISES is the canonical pool; the index arrays below select subsets.
// To change the game tree, edit RAISES or those arrays.
pub const OPENS: [Chips; 4] = [2, 3, 4, 5];

/// Canonical raise pool as pot-relative (numerator, denominator) fractions.
pub const RAISES: [(Chips, Chips); 10] = [
    (1, 4),
    (1, 3),
    (1, 2),
    (2, 3),
    (3, 4),
    (1, 1),
    (5, 4),
    (3, 2),
    (2, 1),
    (3, 1),
];

#[rustfmt::skip]
pub const PLURIBUS_INDICES: [&[usize]; 12] = [
    &[],              // (Pref, 0) opens — see OPENS
    &[5, 8, 9],       // (Pref, 1) 3-bet:   [1:1, 2:1, 3:1]
    &[5, 8],          // (Pref, N) 4-bet+:  [1:1, 2:1]
    &[0, 2, 5, 8],    // (Flop, 0):         [1/4, 1/2, 1:1, 2:1]
    &[2, 5],          // (Flop, 1):         [1/2, 1:1]
    &[5],             // (Flop, N):         [1:1]
    &[1, 2, 5, 8],    // (Turn, 0):         [1/3, 1/2, 1:1, 2:1]
    &[5, 8],          // (Turn, 1):         [1:1, 2:1]
    &[5],             // (Turn, N):         [1:1]
    &[1, 2, 5, 8],    // (Rive, 0):         [1/3, 1/2, 1:1, 2:1]
    &[5, 8],          // (Rive, 1):         [1:1, 2:1]
    &[5],             // (Rive, N):         [1:1]
];

// Taper and Narrow shrink the later streets so a full-history key stays tractable. An empty
// row leaves only Shove as a raise.
#[rustfmt::skip]
pub const TAPER_INDICES: [&[usize]; 12] = [
    &[],              // (Pref, 0) opens — see OPENS
    &[5, 8, 9],       // (Pref, 1) 3-bet:   [1:1, 2:1, 3:1]
    &[5, 8],          // (Pref, N) 4-bet+:  [1:1, 2:1]
    &[0, 2, 5, 8],    // (Flop, 0):         [1/4, 1/2, 1:1, 2:1]
    &[2, 5],          // (Flop, 1):         [1/2, 1:1]
    &[5],             // (Flop, N):         [1:1]
    &[2, 5],          // (Turn, 0):         [1/2, 1:1]
    &[5],             // (Turn, 1):         [1:1]
    &[],              // (Turn, N):         shove only
    &[5],             // (Rive, 0):         [1:1]
    &[],              // (Rive, 1):         shove only
    &[],              // (Rive, N):         shove only
];

#[rustfmt::skip]
pub const NARROW_INDICES: [&[usize]; 12] = [
    &[],              // (Pref, 0) opens — see OPENS
    &[5, 8, 9],       // (Pref, 1) 3-bet:   [1:1, 2:1, 3:1]
    &[5, 8],          // (Pref, N) 4-bet+:  [1:1, 2:1]
    &[2, 5],          // (Flop, 0):         [1/2, 1:1]
    &[5],             // (Flop, 1):         [1:1]
    &[5],             // (Flop, N):         [1:1]
    &[2, 5],          // (Turn, 0):         [1/2, 1:1]
    &[5],             // (Turn, 1):         [1:1]
    &[5],             // (Turn, N):         [1:1]
    &[5],             // (Rive, 0):         [1:1]
    &[5],             // (Rive, 1):         [1:1]
    &[],              // (Rive, N):         shove only
];

// Slumbot regime: uniform grid (½ pot, full pot) at every street/depth. UI also offers Min Bet
// and All In, handled by Edge::Raise (min coercion) and Edge::Shove respectively.
pub const SLUMBOT_INDICES: &[usize] = &[2, 5];

// GAME PACING (milliseconds, at `Tempo::Table`). Beats, not delays: each is
// a state change a player should perceive separately.
pub const PACE_DEAL_HOLE: u64 = 300;
pub const PACE_DEAL_BOARD: u64 = 450;
/// Think time for bot actions, drawn uniformly from this range.
///
/// Flat by construction: the draw is independent of the decision, so a long
/// pause is never a tell. Correlating it with hand strength would read as
/// warmer and leak the thing the bot is trying not to give away.
pub const PACE_BOT_THINK_MIN: u64 = 500;
pub const PACE_BOT_THINK_MAX: u64 = 1500;
/// Window for voluntary card reveals at showdown.
pub const PACE_SHOWDOWN: u64 = 1200;
/// Pause between hands (after settlement, before next deal).
pub const PACE_RESULTS: u64 = 2500;
/// Longest any seat without a clock of its own, a bot's, may take to decide.
/// Also the default player clock, [`Window::Ten`].
pub const PACE_DECISION: u64 = 10000;
/// How long an untimed wait — a clock turned off, a hand dealt by hand —
/// holds a room open before treating the player as gone.
pub const PACE_ABANDON: u64 = 300_000;
/// Timeout for room startup (waiting for WebSocket connection).
pub const PACE_ROOM_STARTUP: u64 = 30000;

/// Maximum consecutive all-timeout hands before ending session.
pub const MAX_IDLE_HANDS: usize = 3;

// K-MEANS CLUSTERING — STRUCTURAL CONSTANTS Cluster counts are const-generic / array-size;
// can't be runtime config.
const _: () = assert!(KMEANS_FLOP_CLUSTER_COUNT <= KMEANS_MAX_CLUSTER_COUNT);

const _: () = assert!(KMEANS_TURN_CLUSTER_COUNT <= KMEANS_MAX_CLUSTER_COUNT);

const _: () = assert!(KMEANS_EQTY_CLUSTER_COUNT <= KMEANS_MAX_CLUSTER_COUNT);

pub const KMEANS_MAX_CLUSTER_COUNT: usize = 256;

/// Number of flop buckets (distributions over turn clusters).
pub const KMEANS_FLOP_CLUSTER_COUNT: usize = 256;

/// Number of turn buckets (distributions over river equity).
pub const KMEANS_TURN_CLUSTER_COUNT: usize = 256;

/// Equity histogram resolution (0%, 1%, ..., 100%).
pub const KMEANS_EQTY_CLUSTER_COUNT: usize = 101;

#[cfg(feature = "server")]
pub(crate) static INTERRUPTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Optional training deadline from `TRAIN_DURATION` env var.
#[cfg(feature = "server")]
pub(crate) static DEADLINE: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::<std::time::Instant>::new();
