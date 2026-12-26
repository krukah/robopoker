use crate::LitmusError;

/// Why one case's lookup fails: its catalog refs, or the backend behind `Ops`.
#[derive(Debug, thiserror::Error)]
pub enum EvaluateError<E>
where
    E: std::fmt::Display + std::fmt::Debug,
{
    #[error(transparent)]
    Litmus(#[from] LitmusError),
    #[error("{0}")]
    Ops(E),
}
