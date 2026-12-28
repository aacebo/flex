use flex_core::CoreError;

#[derive(Debug, thiserror::Error)]
pub enum ComposeError {
    #[error(transparent)]
    Core(#[from] CoreError),

    #[error("{0} not found")]
    NotFound(String),

    #[error("{0} already exists")]
    Conflict(String),

    #[error("{0}")]
    Compatibility(String),

    #[error("{0}")]
    Unauthorized(String),

    #[error("{0}")]
    Validation(String),

    #[error("Invalid {subject}\n\texpected => {expected}\n\tfound => {found}")]
    Invalid {
        subject: String,
        expected: String,
        found: String,
    },
}
