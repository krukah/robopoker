use super::*;

/// Why one [`CLI`] command failed; the prompt prints it and reads the next line.
#[derive(Debug, thiserror::Error)]
pub enum CliError {
    #[error(transparent)]
    Parse(#[from] clap::Error),
    #[error(transparent)]
    Query(#[from] TopologyError),
    #[error(transparent)]
    Write(#[from] std::io::Error),
    #[error("invalid abstraction target")]
    Abstraction,
    #[error("invalid distance targets")]
    Distance,
    #[error("invalid equity target")]
    Equity,
    #[error("invalid population target")]
    Population,
    #[error("invalid similarity target")]
    Similar,
    #[error("invalid neighborhood target")]
    Nearby,
    #[error("invalid histogram target")]
    Composition,
    #[error("invalid mechinterp target")]
    Mechinterp,
}
