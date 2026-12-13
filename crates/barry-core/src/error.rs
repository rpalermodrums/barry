use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum BarryError {
    #[error("amadeus theory error: {0}")]
    Theory(#[from] amadeus_core::TheoryError),

    #[error("invalid movement: {0}")]
    InvalidMovement(String),

    #[error("invalid half-step rule: {0}")]
    InvalidHalfStepRule(String),

    #[error("harmonization failed: {0}")]
    HarmonizationFailed(String),
}
