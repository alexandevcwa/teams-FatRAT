use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum DomainError {
    #[error("Invalid option '{option}': {reason}")]
    InvalidOption { option: String, reason: String },

    #[error("Unknown configuration option '{0}'. Use 'show options' to list valid keys.")]
    UnknownOption(String),

    #[error("Actuator failure in '{backend}': {message}")]
    ActuatorFailure { backend: String, message: String },

    #[error("No operational backend available for {capability}")]
    NoBackendAvailable { capability: &'static str },
}

pub type DomainResult<T> = Result<T, DomainError>;
