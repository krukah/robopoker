use crate::*;

/// Everything that can go wrong reading, replaying, or walking a hand history.
#[derive(Debug, thiserror::Error)]
pub enum PhhError {
    #[error("reading {}: {source}", path.display())]
    Io {
        path: std::path::PathBuf,
        source: std::io::Error,
    },
    #[error("parsing {}: {source}", path.display())]
    File {
        path: std::path::PathBuf,
        source: Box<PhhError>,
    },
    #[error(transparent)]
    Toml(#[from] toml::de::Error),
    #[error(transparent)]
    Int(#[from] std::num::ParseIntError),
    #[error(transparent)]
    Chips(#[from] std::num::TryFromIntError),
    #[error("missing or non-{expected} `{key}`")]
    Field { key: TomlKey, expected: TomlShape },
    #[error("non-{expected} in `{key}`")]
    Element { key: TomlKey, expected: TomlShape },
    // lint:allow(stringly-error, type-comment) the raw action line that matched no PHH command
    #[error("unrecognized action {0:?}")]
    Action(String),
    #[error(transparent)]
    Cards(#[from] deuce::CardError),
    // lint:allow(stringly-error, type-comment) the raw seat token that is not `p<i>`
    #[error("expected p<i>, got {0:?}")]
    SeatFormat(String),
    #[error("seat p{seat} out of range for {n} players")]
    SeatRange { seat: usize, n: usize },
    // lint:allow(stringly-error, type-comment) the raw variant code from the file, which names no supported game
    #[error("variant {0} is not no-limit hold'em")]
    Variant(String),
    #[error("`cbr {to}` does not exceed seat {seat}'s stake of {stake}")]
    Raise { to: Amount, seat: usize, stake: Amount },
    #[error("no contenders for the pot")]
    NoContenders,
    #[error("seat {0} reached showdown without hole cards")]
    Hidden(usize),
    #[error("side pot layer at {0} has no eligible claimant")]
    Unclaimed(Amount),
    #[error("{0} board cards is not a hold'em street")]
    Street(usize),
    #[error("blind {big} is not a whole multiple of the engine's {engine}")]
    Scale { big: Amount, engine: pokerkit::Chips },
    #[error("record seats {record} does not match engine seats {engine}")]
    Seats { record: usize, engine: usize },
}
