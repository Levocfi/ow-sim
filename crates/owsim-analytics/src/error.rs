use owsim_domain::DomainError;
use owsim_sim::SimError;
use thiserror::Error;

/// Represents analytical and optimization failures.
#[derive(Debug, Error)]
pub enum AnalyticsError {
    #[error(transparent)]
    Domain(#[from] DomainError),
    #[error(transparent)]
    Sim(#[from] SimError),
    #[error("no eligible heroes remain for role {0:?} after applying bans")]
    NoEligibleHeroes(owsim_domain::Role),
}
