/// Why a `phh-cli` run stopped.
#[derive(Debug, thiserror::Error)]
pub(crate) enum CliError {
    #[error(transparent)]
    Phh(#[from] phh::PhhError),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Http(#[from] reqwest::Error),
    // lint:allow(stringly-error, type-comment) the raw `--variant` argument, which names no variant
    #[error("unknown variant `{0}`")]
    Variant(String),
    #[error("`fish` has no blueprint to score")]
    Fish,
    #[error("no hands")]
    NoHands,
    #[error("{settlement} settlement and {order} turn-order failures")]
    Conformance { settlement: usize, order: usize },
}
