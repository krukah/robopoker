use crate::Family;
use kicker::SPR;

/// Why a scenario catalog fails to load, expand, or resolve into a witness.
#[derive(Debug, thiserror::Error)]
pub enum LitmusError {
    #[error("read {}: {source}", path.display())]
    Read {
        path: std::path::PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("parse {}: {source}", path.display())]
    Schema {
        path: std::path::PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("family `{}`: `hands_seq` and `histories_seq` are mutually exclusive", .0.name_template())]
    Exclusive(Box<Family>),
    #[error("family `{}`: unknown matrix key among {:?}", .0.name_template(), .0.matrix().keys())]
    Axis(Box<Family>),
    #[error("matrix value must be a string, got {0}")]
    Scalar(serde_json::Value),
    #[error("matrix value must be an array of 2 strings, got {0}")]
    Pair(serde_json::Value),
    #[error("unknown hand ref")]
    Hand,
    #[error("history ref must be `street.name`")]
    Dotted,
    #[error("unknown street in history ref")]
    Street,
    #[error("unknown history ref")]
    History,
    #[error("expected_spr must be committed|low|mid|deep")]
    Claim,
    #[error(
        "history declares expected_spr=`{want}` but witness lands at SPR=`{actual}`; fix `stacks`/`past` or `expected_spr`"
    )]
    Spr { want: SPR, actual: SPR },
    #[error("history after {0} actions reaches no street of its board")]
    Unreached(usize),
    #[error("observation does not parse")]
    Observation,
    #[error("action does not parse")]
    Action,
    #[error(transparent)]
    Parse(#[from] kicker::ParseError),
    #[error(transparent)]
    Play(#[from] kicker::PlayError),
}
