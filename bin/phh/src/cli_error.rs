/// Why a `phh-cli` run failed.
#[derive(Debug, thiserror::Error)]
pub(crate) enum CliError {
    #[error(transparent)]
    Phh(#[from] phh::PhhError),
    #[error("writing the report: {0}")]
    Io(#[from] std::io::Error),
    #[error("http: {0}")]
    Http(#[from] reqwest::Error),
    #[error("no hands")]
    Empty,
    #[error("unknown variant")]
    Variant,
    #[error("`fish` has no blueprint to score")]
    Fish,
    #[error("{settlement} settlement and {order} turn-order failures")]
    Conformance { settlement: usize, order: usize },
}
