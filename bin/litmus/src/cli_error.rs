/// Why a litmus CLI run stopped.
#[derive(Debug, thiserror::Error)]
pub(crate) enum CliError {
    #[error(transparent)]
    Litmus(#[from] litmus::LitmusError),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}
