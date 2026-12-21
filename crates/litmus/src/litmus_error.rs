use crate::{Family, MatrixField};
use deuce::CardError;
use kicker::{NotationError, RuleError, SPR, Witness};

/// Everything that can go wrong loading, resolving, or running the litmus catalog.
#[derive(Debug, thiserror::Error)]
pub enum LitmusError {
    #[error("read {}: {source}", path.display())]
    Read {
        path: std::path::PathBuf,
        source: std::io::Error,
    },
    #[error("parse {}: {source}", path.display())]
    Json {
        path: std::path::PathBuf,
        source: serde_json::Error,
    },
    // lint:allow(stringly-error, type-comment) the raw hand ref from scenarios.json that names no hand
    #[error("unknown hand `{0}`")]
    UnknownHand(String),
    // lint:allow(stringly-error, type-comment) the raw history ref from scenarios.json that is not dotted
    #[error("history ref `{0}` must be `street.name`")]
    HistoryRef(String),
    // lint:allow(stringly-error, type-comment) the raw history ref whose street names no group
    #[error("unknown street in history ref `{0}`")]
    UnknownStreet(String),
    // lint:allow(stringly-error, type-comment) the raw history ref whose name is not in its street
    #[error("unknown history `{0}`")]
    UnknownHistory(String),
    #[error("turn: {0}")]
    Turn(#[source] NotationError),
    #[error("observation: {0}")]
    Observation(#[source] CardError),
    #[error("action: {0}")]
    Action(#[source] NotationError),
    #[error("witness build: {0}")]
    Witness(#[source] RuleError),
    #[error("expected_spr: {0}")]
    Spr(#[source] NotationError),
    #[error(
        "witness {witness} declares expected_spr=`{claim}` but lands at SPR=`{actual}`. \
         Fix `stacks`/`past` or correct `expected_spr`."
    )]
    SprMismatch {
        witness: Box<Witness>,
        claim: SPR,
        actual: SPR,
    },
    #[error("edge: {0}")]
    Edge(#[source] NotationError),
    #[error("family `{}`: `hands_seq` and `histories_seq` are mutually exclusive", .0.name_template())]
    Exclusive(Box<Family>),
    // lint:allow(stringly-error, type-comment) the raw matrix key from scenarios.json that names no axis
    #[error("unknown matrix key `{key}` in family `{}`", family.name_template())]
    MatrixKey { key: String, family: Box<Family> },
    #[error("matrix `{field}` value must be string, got {value}")]
    MatrixString {
        field: MatrixField,
        value: serde_json::Value,
    },
    #[error("matrix `{field}` value must be array of 2 strings, got {value}")]
    MatrixPair {
        field: MatrixField,
        value: serde_json::Value,
    },
    #[error("matrix `{field}` value must be length 2, got {len}")]
    MatrixLength { field: MatrixField, len: usize },
    #[error("matrix `{field}` element must be string, got {value}")]
    MatrixElement {
        field: MatrixField,
        value: serde_json::Value,
    },
    #[error("{0}")]
    Backend(Box<dyn std::error::Error + Send + Sync>),
}
