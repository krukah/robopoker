use crate::*;

/// Why a `.phh` file fails to load, replay, or walk through the engine.
#[derive(Debug, thiserror::Error)]
pub enum PhhError {
    #[error("reading {}: {source}", path.display())]
    Read {
        path: std::path::PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("parsing {}: {source}", path.display())]
    Load {
        path: std::path::PathBuf,
        #[source]
        source: Box<PhhError>,
    },
    #[error("writing output: {0}")]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Toml(#[from] toml::de::Error),
    #[error("missing or non-string `variant`")]
    Variant,
    #[error("missing or non-numeric `starting_stacks`")]
    Stacks,
    #[error("missing `actions`, or an action that is not a string")]
    Actions,
    #[error("unrecognized action")]
    Action,
    #[error("expected a 1-based seat p<i>")]
    Seat,
    #[error("seat {seat} out of range for {n} players")]
    Range { seat: usize, n: usize },
    #[error("invalid number: {0}")]
    Int(#[from] std::num::ParseIntError),
    #[error("invalid cards")]
    Cards,
    #[error("variant is not no-limit hold'em")]
    Game,
    #[error("`cbr {to}` does not exceed seat {seat}'s stake of {stake}")]
    Raise { seat: usize, to: Amount, stake: Amount },
    #[error("no contenders for the pot")]
    Contenders,
    #[error("seat {0} reached showdown without hole cards")]
    Hole(usize),
    #[error("side pot layer at {0} has no eligible claimant")]
    Layer(Amount),
    #[error("{0} board cards is not a hold'em street")]
    Board(usize),
    #[error("blind {0} is not a whole multiple of the engine's {big}", big = pokerkit::B_BLIND)]
    Scale(Amount),
    #[error("record seats {record} does not match engine seats {engine}")]
    Seats { record: usize, engine: usize },
    #[error("stack does not fit the engine's chips: {0}")]
    Chips(#[from] std::num::TryFromIntError),
}
