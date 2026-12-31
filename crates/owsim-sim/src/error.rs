use owsim_domain::DomainError;
use thiserror::Error;

/// Represents simulation compilation and execution errors.
#[derive(Debug, Error)]
pub enum SimError {
    #[error(transparent)]
    Domain(#[from] DomainError),
    #[error("simulation trial count must be at least 1")]
    ZeroTrials,
    #[error("dataset has no heroes to compile")]
    EmptyDataset,
}
